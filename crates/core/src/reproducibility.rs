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

/// The replicates a block of the evaluations holds: its values of one cell fit a cache.
const BLOCK: usize = 128;

/// The error of every half of `halves` (ascending indices of the replicates of a half, the
/// other half is the rest) for the values of one cell.
fn cell_errors(values: &[f64], halves: &[Vec<u32>], options: &EcfOptions) -> Vec<f64> {
    let (_, stdev) = ecf::mean_stdev(values);
    if stdev == 0.0 || !stdev.is_finite() {
        // a cell without variance is the same in every half
        return vec![0.0; halves.len()];
    }
    let count = options.count;
    let width = 2 * count;
    let step = ecf::step(ecf::final_value(stdev, options.periods), count);
    let mut total = vec![0.0; width];
    let mut sums = vec![0.0; halves.len() * width];
    let mut cursors = vec![0usize; halves.len()];
    let mut block = vec![0.0; BLOCK * width];
    for (b, chunk) in values.chunks(BLOCK).enumerate() {
        let first = b * BLOCK;
        // the evaluations of every replicate of the block: the powers of exp(i x step)
        for (row, x) in block.chunks_exact_mut(width).zip(chunk) {
            let (sin, cos) = (x * step).sin_cos();
            let (mut re, mut im) = (1.0, 0.0);
            for pair in row.as_chunks_mut::<2>().0 {
                pair[0] = re;
                pair[1] = im;
                (re, im) = (re * cos - im * sin, re * sin + im * cos);
            }
            for (sum, value) in total.iter_mut().zip(row.iter()) {
                *sum += value;
            }
        }
        let end = (first + chunk.len()) as u32;
        for ((half, cursor), sum) in halves
            .iter()
            .zip(&mut cursors)
            .zip(sums.chunks_exact_mut(width))
        {
            while let Some(&i) = half.get(*cursor).filter(|i| **i < end) {
                let at = (i as usize - first) * width;
                for (sum, value) in sum.iter_mut().zip(&block[at..at + width]) {
                    *sum += value;
                }
                *cursor += 1;
            }
        }
    }
    halves
        .iter()
        .zip(sums.chunks_exact(width))
        .map(|(half, sum)| {
            let n1 = half.len() as f64;
            let n2 = (values.len() - half.len()) as f64;
            let mut largest = 0.0f64;
            for (sum, total) in sum
                .as_chunks::<2>()
                .0
                .iter()
                .zip(total.as_chunks::<2>().0.iter())
            {
                let re = sum[0] / n1 - (total[0] - sum[0]) / n2;
                let im = sum[1] / n1 - (total[1] - sum[1]) / n2;
                largest = largest.max(re * re + im * im);
            }
            largest.sqrt()
        })
        .collect()
}

/// The EFECT error of every half: the largest error of the cells.
fn errors_of(sample: &Sample, halves: &[Vec<u32>], options: &EcfOptions) -> Vec<f64> {
    let largest = |mut a: Vec<f64>, b: Vec<f64>| {
        for (a, b) in a.iter_mut().zip(b) {
            *a = a.max(b);
        }
        a
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        sample
            .cells()
            .par_iter()
            .map(|cell| cell_errors(cell, halves, options))
            .reduce(|| vec![0.0; halves.len()], largest)
    }
    #[cfg(not(feature = "parallel"))]
    {
        sample
            .cells()
            .iter()
            .map(|cell| cell_errors(cell, halves, options))
            .fold(vec![0.0; halves.len()], largest)
    }
}

fn check(sample: &Sample, options: &SamplingOptions) -> Result<(), Error> {
    if sample.size() < 2 {
        return Err(Error::invalid(format!(
            "a sample of {} replicates has no two halves",
            sample.size()
        )));
    }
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
    check(sample, options)?;
    let n = sample.size();
    let mut stream = Stream::new(options.seed);
    let mut scratch = Vec::new();
    let mut increment = |errors: &mut Vec<f64>| {
        let halves: Vec<Vec<u32>> = (0..options.increment)
            .map(|_| stream.subset(n, n / 2, &mut scratch))
            .collect();
        errors.extend(errors_of(sample, &halves, &options.ecf));
    };
    let mean = |errors: &[f64]| errors.iter().sum::<f64>() / errors.len() as f64;
    let mut errors = Vec::new();
    increment(&mut errors);
    let mut current = mean(&errors);
    let mut change = f64::INFINITY;
    let mut converged = false;
    while progress(errors.len()) {
        if current == 0.0 {
            // equal halves, whatever the halves: nothing to converge
            (change, converged) = (0.0, true);
            break;
        }
        if errors.len() >= options.max_evaluations {
            break;
        }
        increment(&mut errors);
        let next = mean(&errors);
        change = (next - current).abs() / current;
        current = next;
        if change < options.tolerance {
            converged = true;
            break;
        }
    }
    Ok(ErrorSample::new(n, errors, change, converged))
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
    let cell = |(a, b): (&Vec<f64>, &Vec<f64>)| {
        let (_, stdev) = ecf::mean_stdev(a);
        let last = ecf::final_value(stdev, options.periods);
        ecf::compare(
            &ecf::ecf(a, last, options.count),
            &ecf::ecf(b, last, options.count),
        )
    };
    let cells = reference.cells().iter().zip(other.cells());
    Ok(cells.map(cell).fold(0.0, f64::max))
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
        // more replicates than a block, and an odd number of them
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
