//! The test for reproducibility: the distribution of the EFECT error of one sample.
//!
//! A sample is divided at random into two halves, and the EFECT error of the halves is one
//! evaluation: the largest distance of their ECFs over the transform variable, the times and
//! the variables. The evaluations are repeated with new halves until their mean no longer
//! changes. The mean and the standard deviation of the evaluations say how well a second
//! sample of half the size reproduces the first.
//!
//! The ECFs of the halves of a cell are evaluated on one domain, the one of the standard
//! deviation of the whole cell. The evaluations of a replicate therefore do not depend on
//! the half it is drawn into: they are computed once per increment of halves, and a half
//! costs only the sum of the evaluations of its replicates. The cells are independent and
//! are computed in parallel.

use crate::ecf::{self, EcfOptions};
use crate::rng::Stream;
use crate::{Error, Sample};

/// The sampling of the EFECT error in the test for reproducibility.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SamplingOptions {
    /// The evaluation of the ECFs.
    pub ecf: EcfOptions,
    /// The number of evaluations of the error between two checks of the convergence.
    pub increment: usize,
    /// The relative change of the mean of the evaluations below which the sampling ends.
    pub tolerance: f64,
    /// The largest number of evaluations.
    pub max_evaluations: usize,
    /// The seed of the halves.
    pub seed: u64,
}

impl Default for SamplingOptions {
    /// Increments of 100 evaluations until the mean changes by less than 0.1 %, the criterion
    /// of the publication, and 10000 evaluations at most.
    fn default() -> Self {
        Self {
            ecf: EcfOptions::default(),
            increment: 100,
            tolerance: 1e-3,
            max_evaluations: 10_000,
            seed: 0,
        }
    }
}

/// The evaluations of the EFECT error of a test for reproducibility.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ErrorSample {
    /// The size of the sample which was tested.
    pub size: usize,
    /// The evaluations, in the order they were drawn.
    pub errors: Vec<f64>,
    /// The mean of the evaluations.
    pub mean: f64,
    /// The standard deviation of the evaluations (of the population, as the report states it).
    pub stdev: f64,
    /// The relative change of the mean with the last increment.
    pub change: f64,
    /// Whether the mean converged before the largest number of evaluations.
    pub converged: bool,
}

impl ErrorSample {
    fn new(size: usize, errors: Vec<f64>, change: f64, converged: bool) -> Self {
        let (mean, stdev) = ecf::mean_stdev(&errors);
        Self {
            size,
            errors,
            mean,
            stdev,
            change,
            converged,
        }
    }

    /// The standard deviation of the evaluations as an estimate from a sample (with the
    /// divisor `n - 1`), which the test of a curator uses.
    #[must_use]
    pub fn sample_stdev(&self) -> f64 {
        let n = self.errors.len() as f64;
        if n < 2.0 {
            return 0.0;
        }
        self.stdev * (n / (n - 1.0)).sqrt()
    }
}

/// The halves of a group. A replicate is in some of the halves of a group and not in the
/// others, which is one of `2^GROUP` cases: its evaluations are added once to the sum of its
/// case, a bucket, in place of once to each of its halves. The sums of the halves are sums of
/// the buckets.
const GROUP: usize = 8;
/// The numbers of a tile (real and imaginary parts interleaved): the evaluations are summed
/// tile after tile, so that the buckets of all groups stay in the cache of a core.
const TILE: usize = 8;
/// The replicates whose evaluations of a tile are computed before they are summed.
const CHUNK: usize = 32;
/// The buckets of a group.
const BUCKETS: usize = 1 << GROUP;

/// The evaluations of a tile, or a sum of them.
#[derive(Debug, Clone, Copy)]
#[repr(C, align(64))]
struct Tile([f64; TILE]);

impl Tile {
    const ZERO: Self = Self([0.0; TILE]);

    /// The numbers of tiles.
    #[inline(always)]
    fn numbers(tiles: &mut [Self]) -> &mut [[f64; TILE]] {
        // SAFETY: a tile is its numbers (`repr(C)`), and the alignment of the numbers is not
        // above the one of a tile
        unsafe { std::slice::from_raw_parts_mut(tiles.as_mut_ptr().cast(), tiles.len()) }
    }

    #[inline(always)]
    fn add(&mut self, other: &[f64; TILE]) {
        // read as a whole before the sum is written: the numbers are then added in the lanes
        // of a vector, wherever the two are in the memory
        let (mut sum, other) = (self.0, *other);
        for (sum, value) in sum.iter_mut().zip(other) {
            *sum += value;
        }
        self.0 = sum;
    }

    /// Adds every row times its factor, in the order of the rows. A product and a sum, never
    /// a fused one: the numbers are the same with and without the vectors of a processor.
    #[inline(always)]
    fn add_times(&mut self, rows: &[Self], factors: &[f64]) {
        let mut sum = self.0;
        for (row, factor) in rows.iter().zip(factors) {
            let row = row.0;
            for (sum, value) in sum.iter_mut().zip(row) {
                *sum += factor * value;
            }
        }
        self.0 = sum;
    }
}

/// Halves of the replicates of a sample (each with the rest of the replicates as its other
/// half), as the evaluation reads them: in groups, with the halves of a group which hold a
/// replicate as the bits of one byte.
#[derive(Debug, Clone)]
struct Halves<'a> {
    /// The replicates of the sample.
    replicates: usize,
    /// The replicates of every half, as their indices.
    indices: &'a [Vec<u32>],
    /// The replicates of every half.
    sizes: Vec<usize>,
    /// For every group the byte of every replicate.
    masks: Vec<u8>,
}

impl<'a> Halves<'a> {
    /// The halves `halves` (indices of replicates) of a sample of `replicates` replicates.
    fn new(replicates: usize, halves: &'a [Vec<u32>]) -> Self {
        let mut masks = vec![0u8; halves.len().div_ceil(GROUP) * replicates];
        for (h, half) in halves.iter().enumerate() {
            let group = &mut masks[(h / GROUP) * replicates..][..replicates];
            for i in half {
                group[*i as usize] |= 1 << (h % GROUP);
            }
        }
        Self {
            replicates,
            indices: halves,
            sizes: halves.iter().map(Vec::len).collect(),
            masks,
        }
    }

    fn len(&self) -> usize {
        self.sizes.len()
    }

    fn groups(&self) -> usize {
        self.len().div_ceil(GROUP)
    }
}

/// The error of every half of `halves` for the values of one cell.
fn cell_errors(values: &[f64], halves: &Halves<'_>, options: &EcfOptions) -> Vec<f64> {
    ecf::dispatch!(cell_errors_wide(values, halves, options), cell_errors_plain)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn cell_errors_wide(values: &[f64], halves: &Halves<'_>, options: &EcfOptions) -> Vec<f64> {
    cell_errors_inline(values, halves, options, |powers, first, rows| {
        powers.advance_wide(first, rows);
    })
}

fn cell_errors_plain(values: &[f64], halves: &Halves<'_>, options: &EcfOptions) -> Vec<f64> {
    cell_errors_inline(values, halves, options, ecf::Powers::advance)
}

#[inline(always)]
fn cell_errors_inline(
    values: &[f64],
    halves: &Halves<'_>,
    options: &EcfOptions,
    advance: impl Fn(&mut ecf::Powers, usize, &mut [[f64; TILE]]),
) -> Vec<f64> {
    let (_, stdev) = ecf::mean_stdev(values);
    if stdev == 0.0 || !stdev.is_finite() {
        // a cell without variance is the same in every half
        return vec![0.0; halves.len()];
    }
    let n = values.len();
    debug_assert_eq!(n, halves.replicates);
    let step = ecf::step(ecf::final_value(stdev, options.periods), options.count);
    match Distinct::of(values) {
        Some(distinct) => distinct_errors(&distinct, halves, step, options, advance),
        None => bucket_errors(values, halves, step, options, advance),
    }
}

/// The error of every half of `halves` for the values of one cell, whose evaluations have
/// the step `step`: the evaluations of every replicate are summed in the buckets of its
/// halves.
#[inline(always)]
fn bucket_errors(
    values: &[f64],
    halves: &Halves<'_>,
    step: f64,
    options: &EcfOptions,
    advance: impl Fn(&mut ecf::Powers, usize, &mut [[f64; TILE]]),
) -> Vec<f64> {
    let n = values.len();
    // the evaluations of a replicate are the powers of exp(i x step): its rotation, and the
    // power the next tile begins with
    let mut powers = ecf::Powers::new(values, step);
    let groups = halves.groups();
    let mut buckets = vec![Tile::ZERO; groups * BUCKETS];
    let mut rows = vec![Tile::ZERO; CHUNK.min(n)];
    let mut largest = vec![0.0f64; halves.len()];
    let mut done = 0;
    while done < options.count {
        // the last tile may reach beyond the evaluations: what is beyond is summed as well,
        // and not compared
        let pairs = (options.count - done).min(TILE / 2);
        let tables = buckets.as_chunks_mut::<BUCKETS>().0;
        for first in (0..n).step_by(CHUNK) {
            let rows = &mut rows[..CHUNK.min(n - first)];
            advance(&mut powers, first, Tile::numbers(rows));
            for (group, table) in tables.iter_mut().enumerate() {
                let masks = &halves.masks[group * n + first..][..rows.len()];
                for (mask, row) in masks.iter().zip(rows.iter()) {
                    table[usize::from(*mask)].add(&row.0);
                }
            }
        }
        for (group, table) in tables.iter_mut().enumerate() {
            // the last group may have fewer halves: its replicates have no higher bits
            let bits = (halves.len() - group * GROUP).min(GROUP);
            let mut sums = [Tile::ZERO; GROUP];
            for (bit, sum) in sums.iter_mut().enumerate().take(bits).rev() {
                // the buckets of the replicates in the half, and the ones of the others:
                // added to those, the buckets are the ones of the halves before this one
                let (others, own) = table[..2 << bit].split_at_mut(1 << bit);
                for (other, own) in others.iter_mut().zip(own.iter()) {
                    sum.add(&own.0);
                    other.add(&own.0);
                }
            }
            // what is left is the sum of all replicates
            let total = table[0];
            for (bit, sum) in sums.iter().enumerate().take(bits) {
                let h = group * GROUP + bit;
                let n1 = halves.sizes[h] as f64;
                let n2 = (n - halves.sizes[h]) as f64;
                let evaluations = (sum.0.as_chunks::<2>().0.iter()).zip(total.0.as_chunks::<2>().0);
                for (sum, total) in evaluations.take(pairs) {
                    let re = sum[0] / n1 - (total[0] - sum[0]) / n2;
                    let im = sum[1] / n1 - (total[1] - sum[1]) / n2;
                    largest[h] = largest[h].max(re * re + im * im);
                }
            }
            table.fill(Tile::ZERO);
        }
        done += pairs;
    }
    largest.into_iter().map(f64::sqrt).collect()
}

/// The replicates of a cell per distinct value at least, for the cell to be summed by its
/// distinct values: with fewer, the sums of the buckets of all replicates are as fast or
/// faster (the two take the same time at 4 replicates per value).
const REPEATS: usize = 8;

/// The distinct values of a cell whose replicates repeat few values, as the counts of a
/// stochastic simulation do: the evaluations of a replicate depend on its value only, so
/// they are computed once per value, and a half is the sum of the evaluations of the values
/// times the number of its replicates with each.
#[derive(Debug, Clone)]
struct Distinct {
    /// The distinct values, ascending.
    values: Vec<f64>,
    /// For every replicate the index of its value.
    of: Vec<u32>,
}

impl Distinct {
    /// The distinct values of `values`, `None` for a cell with fewer than [`REPEATS`]
    /// replicates per distinct value: it depends on the values only.
    fn of(values: &[f64]) -> Option<Self> {
        let most = values.len() / REPEATS;
        if most == 0 {
            return None;
        }
        // a table of the values seen, by their bits: a cell of many values is left as soon
        // as it has one too many, after a few of its replicates
        let size = (4 * most).next_power_of_two();
        let shift = 64 - size.trailing_zeros();
        const EMPTY: u32 = u32::MAX;
        let mut table = vec![EMPTY; size];
        let mut found: Vec<f64> = Vec::with_capacity(most);
        let mut of = Vec::with_capacity(values.len());
        for value in values {
            let bits = value.to_bits();
            let mut at = (bits.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> shift) as usize;
            let index = loop {
                let index = table[at];
                if index == EMPTY {
                    if found.len() == most {
                        return None;
                    }
                    table[at] = found.len() as u32;
                    found.push(*value);
                    break found.len() as u32 - 1;
                }
                if found[index as usize].to_bits() == bits {
                    break index;
                }
                at = (at + 1) & (size - 1);
            };
            of.push(index);
        }
        // in the order of the values, so the sums do not depend on the order of the replicates
        let mut order: Vec<u32> = (0..found.len() as u32).collect();
        order.sort_unstable_by(|a, b| found[*a as usize].total_cmp(&found[*b as usize]));
        let mut rank = vec![0u32; found.len()];
        for (rank_of, index) in order.iter().enumerate() {
            rank[*index as usize] = rank_of as u32;
        }
        for index in &mut of {
            *index = rank[*index as usize];
        }
        Some(Self {
            values: order.iter().map(|index| found[*index as usize]).collect(),
            of,
        })
    }
}

/// The error of every half of `halves` for a cell of the distinct values `distinct`, whose
/// evaluations have the step `step`.
#[inline(always)]
fn distinct_errors(
    distinct: &Distinct,
    halves: &Halves<'_>,
    step: f64,
    options: &EcfOptions,
    advance: impl Fn(&mut ecf::Powers, usize, &mut [[f64; TILE]]),
) -> Vec<f64> {
    let (n, d) = (distinct.of.len(), distinct.values.len());
    // the replicates of every value: in the sample, and in every half
    let mut all = vec![0.0f64; d];
    for index in &distinct.of {
        all[*index as usize] += 1.0;
    }
    let mut counts = vec![0.0f64; halves.len() * d];
    for (half, counts) in halves.indices.iter().zip(counts.chunks_exact_mut(d)) {
        for replicate in half {
            counts[distinct.of[*replicate as usize] as usize] += 1.0;
        }
    }
    let mut powers = ecf::Powers::new(&distinct.values, step);
    let mut rows = vec![Tile::ZERO; CHUNK.min(d)];
    let mut sums = vec![Tile::ZERO; halves.len()];
    let mut largest = vec![0.0f64; halves.len()];
    let mut done = 0;
    while done < options.count {
        // the last tile may reach beyond the evaluations, as the one of the buckets
        let pairs = (options.count - done).min(TILE / 2);
        let mut total = Tile::ZERO;
        for first in (0..d).step_by(CHUNK) {
            let rows = &mut rows[..CHUNK.min(d - first)];
            advance(&mut powers, first, Tile::numbers(rows));
            total.add_times(rows, &all[first..]);
            for (sum, counts) in sums.iter_mut().zip(counts.chunks_exact(d)) {
                sum.add_times(rows, &counts[first..]);
            }
        }
        for (h, sum) in sums.iter_mut().enumerate() {
            let n1 = halves.sizes[h] as f64;
            let n2 = (n - halves.sizes[h]) as f64;
            let evaluations = (sum.0.as_chunks::<2>().0.iter()).zip(total.0.as_chunks::<2>().0);
            for (sum, total) in evaluations.take(pairs) {
                let re = sum[0] / n1 - (total[0] - sum[0]) / n2;
                let im = sum[1] / n1 - (total[1] - sum[1]) / n2;
                largest[h] = largest[h].max(re * re + im * im);
            }
            *sum = Tile::ZERO;
        }
        done += pairs;
    }
    largest.into_iter().map(f64::sqrt).collect()
}

/// The EFECT error of every half: the largest error of the cells.
fn errors_of(sample: &Sample, halves: &[Vec<u32>], options: &EcfOptions) -> Vec<f64> {
    let mut largest = vec![0.0f64; halves.len()];
    let halves = &Halves::new(sample.size(), halves);
    for errors in crate::map_cells(sample.cells(), |cell| cell_errors(cell, halves, options)) {
        for (largest, error) in largest.iter_mut().zip(errors) {
            *largest = largest.max(error);
        }
    }
    largest
}

fn check_options(options: &SamplingOptions) -> Result<(), Error> {
    if options.ecf.count < 2 || !(options.ecf.periods > 0.0 && options.ecf.periods.is_finite()) {
        return Err(Error::invalid(
            "an ECF needs two evaluations at least over a positive number of periods",
        ));
    }
    if options.increment == 0 {
        return Err(Error::invalid("an increment of no evaluations"));
    }
    Ok(())
}

fn check(sample: &Sample, options: &SamplingOptions) -> Result<(), Error> {
    if sample.size() < 2 {
        return Err(Error::invalid(format!(
            "a sample of {} replicates has no two halves",
            sample.size()
        )));
    }
    check_options(options)
}

/// The EFECT error of the halves of `sample` which `half` (ascending indices of replicates)
/// and the other replicates are.
///
/// # Errors
///
/// For a sample of fewer than two replicates, or options without evaluations.
pub fn error_of_halves(sample: &Sample, half: &[u32], options: &EcfOptions) -> Result<f64, Error> {
    let sampling = SamplingOptions {
        ecf: *options,
        ..SamplingOptions::default()
    };
    check(sample, &sampling)?;
    if half.is_empty()
        || half.len() >= sample.size()
        || !half.windows(2).all(|w| w[0] < w[1])
        || half.last().is_some_and(|i| *i as usize >= sample.size())
    {
        return Err(Error::invalid(
            "a half is an ascending proper subset of the replicates",
        ));
    }
    Ok(errors_of(sample, &[half.to_vec()], options)[0])
}

/// The halves of the increment `increment` of a test for reproducibility of a sample of `n`
/// replicates, each the ascending indices of its replicates: they depend on the seed and the
/// index of the increment only.
#[must_use]
pub fn halves_of(n: usize, options: &SamplingOptions, increment: usize) -> Vec<Vec<u32>> {
    let seed = Stream::new(options.seed).next_u64()
        ^ (increment as u64 + 1).wrapping_mul(0xd6e8_feb8_6659_fd93);
    let mut stream = Stream::new(seed);
    let mut scratch = Vec::new();
    (0..options.increment)
        .map(|_| stream.subset(n, n / 2, &mut scratch))
        .collect()
}

/// The evaluations of the increment `increment` (from 0) of the test for reproducibility of
/// `sample`.
///
/// The halves of an increment depend on the size of the sample, the seed and the index of the
/// increment only. The evaluations of a sample are therefore the largest ones, evaluation by
/// evaluation, of its parts: samples of the same replicates with a part of the times or
/// variables each, which may be evaluated apart (in the workers of a page).
///
/// # Errors
///
/// For a sample of fewer than two replicates, or options without evaluations.
pub fn increment_errors(
    sample: &Sample,
    options: &SamplingOptions,
    increment: usize,
) -> Result<Vec<f64>, Error> {
    check(sample, options)?;
    let halves = halves_of(sample.size(), options, increment);
    Ok(errors_of(sample, &halves, &options.ecf))
}

/// The sampling of the EFECT error of a test for reproducibility: it takes the evaluations
/// of the increments ([`increment_errors`]) one after the other and decides when the mean
/// converged.
#[derive(Debug, Clone)]
pub struct Sampler {
    size: usize,
    options: SamplingOptions,
    errors: Vec<f64>,
    increments: usize,
    mean: f64,
    change: f64,
    converged: bool,
    done: bool,
}

impl Sampler {
    /// A sampling of a sample of `size` replicates.
    ///
    /// # Errors
    ///
    /// For fewer than two replicates, or options without evaluations.
    pub fn new(size: usize, options: &SamplingOptions) -> Result<Self, Error> {
        if size < 2 {
            return Err(Error::invalid(format!(
                "a sample of {size} replicates has no two halves"
            )));
        }
        check_options(options)?;
        Ok(Self {
            size,
            options: *options,
            errors: Vec::new(),
            increments: 0,
            mean: 0.0,
            change: f64::INFINITY,
            converged: false,
            done: false,
        })
    }

    /// The index of the increment to evaluate next, `None` once the sampling ended.
    #[must_use]
    pub fn next(&self) -> Option<usize> {
        (!self.done).then_some(self.increments)
    }

    /// The number of evaluations so far.
    #[must_use]
    pub fn evaluations(&self) -> usize {
        self.errors.len()
    }

    /// The relative change of the mean with the last increment.
    #[must_use]
    pub fn change(&self) -> f64 {
        self.change
    }

    /// Takes the evaluations of the next increment.
    ///
    /// # Errors
    ///
    /// After the end of the sampling, or for evaluations which are not the ones of an
    /// increment.
    pub fn push(&mut self, errors: &[f64]) -> Result<(), Error> {
        if self.done {
            return Err(Error::invalid("the sampling ended"));
        }
        if errors.len() != self.options.increment || errors.iter().any(|e| !e.is_finite()) {
            return Err(Error::invalid(format!(
                "an increment is {} evaluations",
                self.options.increment
            )));
        }
        self.errors.extend_from_slice(errors);
        self.increments += 1;
        let mean = self.errors.iter().sum::<f64>() / self.errors.len() as f64;
        if mean == 0.0 {
            // equal halves, whatever the halves: nothing to converge
            (self.change, self.converged, self.done) = (0.0, true, true);
        } else if self.increments > 1 {
            self.change = (mean - self.mean).abs() / self.mean;
            self.converged = self.change < self.options.tolerance;
            self.done = self.converged;
        }
        self.mean = mean;
        if self.errors.len() >= self.options.max_evaluations {
            self.done = true;
        }
        Ok(())
    }

    /// Ends the sampling: its evaluations.
    ///
    /// # Errors
    ///
    /// Without an increment.
    pub fn finish(self) -> Result<ErrorSample, Error> {
        if self.errors.is_empty() {
            return Err(Error::invalid("a sampling without evaluations"));
        }
        Ok(ErrorSample::new(
            self.size,
            self.errors,
            self.change,
            self.converged,
        ))
    }
}

/// Samples the EFECT error of `sample` in the test for reproducibility.
///
/// # Errors
///
/// For a sample of fewer than two replicates, or options without evaluations.
pub fn sample_error(sample: &Sample, options: &SamplingOptions) -> Result<ErrorSample, Error> {
    sample_error_with(sample, options, &mut |_| true)
}

/// [`sample_error`], with `progress` called with the number of evaluations after every
/// increment: the sampling ends when it returns `false`.
///
/// # Errors
///
/// As [`sample_error`].
pub fn sample_error_with(
    sample: &Sample,
    options: &SamplingOptions,
    progress: &mut dyn FnMut(usize) -> bool,
) -> Result<ErrorSample, Error> {
    let mut sampler = Sampler::new(sample.size(), options)?;
    while let Some(increment) = sampler.next() {
        sampler.push(&increment_errors(sample, options, increment)?)?;
        if !progress(sampler.evaluations()) {
            break;
        }
    }
    sampler.finish()
}

/// The EFECT error of two samples of the same variables and times: the largest distance of
/// their ECFs, each cell evaluated on the domain of the standard deviation of its values in
/// `reference`.
///
/// # Errors
///
/// If the samples differ in their variables or times, or one is empty.
pub fn error_of_samples(
    reference: &Sample,
    other: &Sample,
    options: &EcfOptions,
) -> Result<f64, Error> {
    if reference.variables() != other.variables() || reference.times() != other.times() {
        return Err(Error::invalid(
            "the samples differ in their variables or their times",
        ));
    }
    if reference.size() == 0 || other.size() == 0 {
        return Err(Error::invalid("an empty sample has no ECF"));
    }
    let cells: Vec<(&Vec<f64>, &Vec<f64>)> = reference.cells().iter().zip(other.cells()).collect();
    let errors = crate::map_cells(&cells, |(a, b)| {
        let (_, stdev) = ecf::mean_stdev(a);
        let last = ecf::final_value(stdev, options.periods);
        ecf::compare(
            &ecf::ecf(a, last, options.count),
            &ecf::ecf(b, last, options.count),
        )
    });
    Ok(errors.into_iter().fold(0.0, f64::max))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sample of `n` replicates of one variable at two times: a normal value and its
    /// square.
    fn normal(n: usize, seed: u64, shift: f64) -> Sample {
        let mut stream = Stream::new(seed);
        let mut sample = Sample::new(vec!["x".into()], vec![0.0, 1.0]).unwrap();
        for _ in 0..n {
            let x = shift + stream.normal();
            sample.push(&[x, x * x]).unwrap();
        }
        sample
    }

    /// The error of a half as its definition: the ECFs of the two halves of every cell.
    fn direct(sample: &Sample, half: &[u32], options: &EcfOptions) -> f64 {
        let rest: Vec<u32> = (0..sample.size() as u32)
            .filter(|i| !half.contains(i))
            .collect();
        let (a, b) = (sample.select(half), sample.select(&rest));
        let mut largest = 0.0f64;
        for (k, cell) in sample.cells().iter().enumerate() {
            let (_, stdev) = ecf::mean_stdev(cell);
            let last = ecf::final_value(stdev, options.periods);
            let ecf_a = ecf::ecf(&a.cells()[k], last, options.count);
            let ecf_b = ecf::ecf(&b.cells()[k], last, options.count);
            largest = largest.max(ecf::compare(&ecf_a, &ecf_b));
        }
        largest
    }

    #[test]
    fn the_error_of_a_half_agrees_with_its_definition() {
        // more replicates than a chunk, and an odd number of them
        let sample = normal(301, 1, 5.0);
        let options = EcfOptions::default();
        let mut stream = Stream::new(9);
        let mut scratch = Vec::new();
        for _ in 0..5 {
            let half = stream.subset(301, 150, &mut scratch);
            let fast = error_of_halves(&sample, &half, &options).unwrap();
            let slow = direct(&sample, &half, &options);
            assert!((fast - slow).abs() < 1e-12, "{fast} {slow}");
        }
    }

    #[test]
    fn the_errors_of_an_increment_agree_with_their_definition() {
        // more replicates than a chunk and an odd number of them, and halves which fill
        // their groups, which leave a group of fewer halves, and a single half
        let sample = normal(611, 5, 2.0);
        for increment in [100, 16, 13, 1] {
            let options = SamplingOptions {
                increment,
                ..SamplingOptions::default()
            };
            let halves = halves_of(611, &options, 0);
            let errors = increment_errors(&sample, &options, 0).unwrap();
            assert_eq!((halves.len(), errors.len()), (increment, increment));
            for (half, fast) in halves.iter().zip(errors) {
                let slow = direct(&sample, half, &options.ecf);
                assert!((fast - slow).abs() < 1e-12, "{fast} {slow}");
            }
        }
    }

    /// A sample of `n` replicates of one variable at two times, as a stochastic simulation
    /// counts: whole numbers which repeat, around 40 and around 400.
    fn counts(n: usize, seed: u64) -> Sample {
        let mut stream = Stream::new(seed);
        let mut sample = Sample::new(vec!["x".into()], vec![0.0, 1.0]).unwrap();
        for _ in 0..n {
            let (a, b) = (stream.normal(), stream.normal());
            sample
                .push(&[(40.0 + 6.0 * a).round(), (400.0 + 20.0 * b).round()])
                .unwrap();
        }
        sample
    }

    #[test]
    fn the_distinct_values_of_a_cell_are_found_where_they_repeat() {
        let values = [
            3.0, -1.0, 3.0, 0.5, -1.0, 3.0, 0.5, 3.0, 3.0, -1.0, 0.5, 3.0,
        ];
        let mut cell = values.repeat(2);
        let distinct = Distinct::of(&cell).unwrap();
        assert_eq!(distinct.values, [-1.0, 0.5, 3.0]);
        for (value, index) in cell.iter().zip(&distinct.of) {
            assert_eq!(distinct.values[*index as usize], *value);
        }
        // one value more than an eighth of the replicates
        cell[0] = 7.0;
        assert!(Distinct::of(&cell).is_none());
        assert!(Distinct::of(&values[..7]).is_none());
        assert!(Distinct::of(&normal(611, 1, 0.0).cells()[0]).is_none());
    }

    #[test]
    fn the_errors_of_repeated_values_agree_with_their_definition() {
        // an odd number of replicates, more values than a chunk in the second cell, and
        // halves which leave a tile of fewer evaluations
        let sample = counts(1201, 8);
        assert!(
            sample
                .cells()
                .iter()
                .all(|cell| Distinct::of(cell).is_some())
        );
        for (increment, count) in [(100, 100), (13, 100), (1, 100), (7, 37)] {
            let options = SamplingOptions {
                increment,
                ecf: EcfOptions {
                    count,
                    ..EcfOptions::default()
                },
                ..SamplingOptions::default()
            };
            let halves = halves_of(1201, &options, 1);
            let errors = increment_errors(&sample, &options, 1).unwrap();
            assert_eq!(errors.len(), increment);
            for (half, fast) in halves.iter().zip(errors) {
                let slow = direct(&sample, half, &options.ecf);
                assert!((fast - slow).abs() < 1e-12, "{fast} {slow}");
            }
        }
    }

    #[test]
    fn the_errors_do_not_depend_on_the_vectors_of_the_processor() {
        let options = SamplingOptions::default();
        // cells summed by their replicates, and cells summed by their distinct values
        for sample in [normal(611, 6, 0.0), counts(611, 6)] {
            let drawn = halves_of(611, &options, 3);
            let halves = Halves::new(611, &drawn);
            for cell in sample.cells() {
                let bits =
                    |errors: Vec<f64>| errors.into_iter().map(f64::to_bits).collect::<Vec<_>>();
                assert_eq!(
                    bits(cell_errors(cell, &halves, &options.ecf)),
                    bits(cell_errors_plain(cell, &halves, &options.ecf))
                );
            }
        }
    }

    #[test]
    fn the_errors_of_a_sample_are_the_largest_ones_of_its_parts() {
        // the parts of the times a page evaluates in its workers
        let whole = normal(611, 7, 1.0);
        let options = SamplingOptions::default();
        let mut parts = Vec::new();
        for (t, time) in [0.0, 1.0].into_iter().enumerate() {
            let mut part = Sample::new(vec!["x".into()], vec![time]).unwrap();
            part.push(&whole.cells()[t]).unwrap();
            parts.push(increment_errors(&part, &options, 2).unwrap());
        }
        let merged: Vec<f64> = (parts[0].iter().zip(&parts[1]))
            .map(|(a, b)| a.max(*b))
            .collect();
        assert_eq!(merged, increment_errors(&whole, &options, 2).unwrap());
    }

    #[test]
    fn the_error_decreases_with_the_size_of_the_sample() {
        let options = SamplingOptions::default();
        let small = sample_error(&normal(100, 2, 0.0), &options).unwrap();
        let large = sample_error(&normal(4000, 2, 0.0), &options).unwrap();
        assert!(small.converged && large.converged);
        assert!(small.errors.len() >= 200 && small.errors.len().is_multiple_of(100));
        assert!(
            large.mean < small.mean / 3.0,
            "{} {}",
            small.mean,
            large.mean
        );
        assert!(small.errors.iter().all(|e| (0.0..=2.0).contains(e)));
        // the same seed, the same evaluations
        assert_eq!(small, sample_error(&normal(100, 2, 0.0), &options).unwrap());
    }

    #[test]
    fn a_constant_sample_has_no_error() {
        let mut sample = Sample::new(vec!["x".into()], vec![0.0]).unwrap();
        sample.push(&[3.0; 10]).unwrap();
        let errors = sample_error(&sample, &SamplingOptions::default()).unwrap();
        assert_eq!(
            (errors.mean, errors.stdev, errors.converged),
            (0.0, 0.0, true)
        );
        assert!(sample_error(&sample.subsample(0..1), &SamplingOptions::default()).is_err());
    }

    #[test]
    fn samples_of_different_distributions_have_a_large_error() {
        let options = EcfOptions::default();
        let a = normal(2000, 3, 0.0);
        let same = error_of_samples(&a, &normal(2000, 4, 0.0), &options).unwrap();
        let shifted = error_of_samples(&a, &normal(2000, 4, 1.0), &options).unwrap();
        assert!(same < 0.1, "{same}");
        assert!(shifted > 0.5, "{shifted}");
        assert_eq!(error_of_samples(&a, &a, &options).unwrap(), 0.0);
    }
}
