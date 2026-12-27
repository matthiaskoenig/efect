//! Empirical distribution functions and the statistics of two of them.
//!
//! The empirical distribution function (EDF) of `n` values is `F(x) = #{values <= x} / n`.
//! It is stored as ascending knots with counts: the count of a knot is the number of values
//! above the knot before and up to the knot, so the EDF is known exactly at every knot,
//! also with ties. An *exact* EDF has every distinct value as a knot. A *compressed* one
//! has a part of them, and between two knots the EDF is known only within the bounds of
//! its values at the two knots; the statistics of a compressed EDF are bounds which err on
//! the safe side.
//!
//! - [`Edf::ks`]: the two-sample statistic of Kolmogorov and Smirnov, the largest
//!   difference of two EDFs.
//! - [`ks_p_value`]: its probability under the null hypothesis, exact for equal sizes.
//! - [`Edf::energy`]: the energy distance of Szekely and Rizzo in one dimension,
//!   `2 * integral (F - G)^2`.
//! - [`holm`]: the adjusted p-values of the procedure of Holm.
//! - [`sample_size`]: the size at which two samples of one distribution differ by no more
//!   than a tolerance.

use crate::Error;

/// An empirical distribution function: ascending knots with the counts of the values up to
/// each.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Edf {
    /// The knots, ascending and distinct. The first is the smallest value, the last the
    /// largest.
    pub values: Vec<f64>,
    /// For every knot the number of values above the knot before and up to the knot.
    pub counts: Vec<u64>,
    /// Whether the knots are all distinct values, so the counts are their multiplicities.
    pub exact: bool,
}

/// The statistic of Kolmogorov and Smirnov of an EDF and a sample.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KsStatistic {
    /// The largest difference at the knots: the statistic of an exact EDF, a lower bound
    /// of it for a compressed one. A test uses it.
    pub lower: f64,
    /// An upper bound of the statistic, equal to `lower` for an exact EDF.
    pub upper: f64,
}

/// The energy distance of an EDF and a sample in one dimension.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Energy {
    /// `2 * integral (F - G)^2`, with a compressed EDF taken as linear between its knots.
    pub value: f64,
    /// The square of the bound of the error of the square root of `value`: 0 for an exact
    /// EDF.
    pub bound_squared: f64,
}

/// The number of values of the ascending `sorted` which are at most `x`.
fn count_le(sorted: &[f64], x: f64) -> usize {
    sorted.partition_point(|v| *v <= x)
}

/// The number of values of the ascending `sorted` which are below `x`.
fn count_lt(sorted: &[f64], x: f64) -> usize {
    sorted.partition_point(|v| *v < x)
}

impl Edf {
    /// The EDF of the ascending values `sorted`, with at most `knots` knots and one: exact
    /// if the values have no more distinct ones than `knots`, or `knots` is 0, and else
    /// compressed to the smallest value and the values of the ranks `ceil(j n / knots)`,
    /// `j = 1 ..= knots`.
    ///
    /// # Panics
    ///
    /// If `sorted` is empty or not ascending.
    #[must_use]
    pub fn new(sorted: &[f64], knots: usize) -> Self {
        assert!(!sorted.is_empty(), "an EDF of no values");
        assert!(
            sorted.windows(2).all(|w| w[0] <= w[1]),
            "the values of an EDF are ascending"
        );
        let n = sorted.len();
        let distinct = 1 + sorted.windows(2).filter(|w| w[0] < w[1]).count();
        let exact = knots == 0 || distinct <= knots;
        let mut values = Vec::with_capacity(if exact { distinct } else { knots + 1 });
        let mut counts = Vec::with_capacity(values.capacity());
        let mut before = 0;
        let mut knot = |value: f64| {
            let upto = count_le(sorted, value);
            if upto > before {
                values.push(value);
                counts.push((upto - before) as u64);
                before = upto;
            }
        };
        if exact {
            let mut at = 0;
            while at < n {
                knot(sorted[at]);
                at = count_le(sorted, sorted[at]);
            }
        } else {
            knot(sorted[0]);
            for j in 1..=knots {
                // ceil(j n / knots), a rank from 1
                let rank = (j * n).div_ceil(knots);
                knot(sorted[rank - 1]);
            }
        }
        Self {
            values,
            counts,
            exact,
        }
    }

    /// The EDF of values in any order.
    ///
    /// # Panics
    ///
    /// If `values` is empty or holds a value which is no number.
    #[must_use]
    pub fn of(values: &[f64], knots: usize) -> Self {
        Self::new(&sorted(values), knots)
    }

    /// The number of values the EDF is of.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.counts.iter().sum()
    }

    /// The largest uncertainty of the EDF between two knots, as a probability: 0 for an
    /// exact EDF, else the largest count after the first less one, over the size.
    #[must_use]
    pub fn resolution(&self) -> f64 {
        if self.exact {
            return 0.0;
        }
        let widest = self.counts.iter().skip(1).max().copied().unwrap_or(1);
        (widest - 1) as f64 / self.size() as f64
    }

    /// The value of the EDF at `x`: exact at a knot and for an exact EDF, else the value at
    /// the knot below `x`, a lower bound.
    #[must_use]
    pub fn at(&self, x: f64) -> f64 {
        let knots = count_le(&self.values, x);
        self.counts[..knots].iter().sum::<u64>() as f64 / self.size() as f64
    }

    /// Checks the EDF: knots and counts of one length, the knots finite and ascending, the
    /// counts positive.
    ///
    /// # Errors
    ///
    /// If it is not consistent.
    pub fn validate(&self) -> Result<(), Error> {
        if self.values.is_empty() || self.values.len() != self.counts.len() {
            return Err(Error::report(
                "a distribution function has as many counts as values, one at least",
            ));
        }
        if self.values.iter().any(|v| !v.is_finite())
            || !self.values.windows(2).all(|w| w[0] < w[1])
        {
            return Err(Error::report(
                "the values of a distribution function are finite and ascending",
            ));
        }
        if self.counts.contains(&0) {
            return Err(Error::report(
                "the counts of a distribution function are positive",
            ));
        }
        Ok(())
    }

    /// The statistic of Kolmogorov and Smirnov of the EDF and the EDF of the ascending
    /// sample `sorted`: the largest difference of the two functions.
    ///
    /// For an exact EDF it is the statistic. For a compressed one `lower` is the largest
    /// difference at the knots and `upper` the largest difference which the values between
    /// the knots can have.
    ///
    /// # Panics
    ///
    /// If `sorted` is empty.
    #[must_use]
    pub fn ks(&self, sorted: &[f64]) -> KsStatistic {
        assert!(!sorted.is_empty(), "a statistic of no values");
        let (n, m) = (self.size() as i128, sorted.len() as i128);
        // differences in units of 1 / (n m), which are whole numbers
        let (mut lower, mut between) = (0i128, 0i128);
        let mut cumulative = 0i128;
        let mut le_before = 0i128;
        for (j, (knot, count)) in self.values.iter().zip(&self.counts).enumerate() {
            let before = cumulative;
            cumulative += *count as i128;
            let lt = count_lt(sorted, *knot) as i128;
            let le = count_le(sorted, *knot) as i128;
            if self.exact || j == 0 {
                // below this knot the EDF is `before`, and the sample reaches `lt` there
                lower = lower.max((lt * n - before * m).abs());
            } else {
                // below this knot the EDF is `before` at least and `cumulative - 1` at most,
                // and the sample is `le_before` at least and `lt` at most
                between = between.max(lt * n - before * m);
                between = between.max((cumulative - 1) * m - le_before * n);
            }
            lower = lower.max((cumulative * m - le * n).abs());
            le_before = le;
        }
        let scale = (n * m) as f64;
        KsStatistic {
            lower: lower as f64 / scale,
            upper: lower.max(between) as f64 / scale,
        }
    }

    /// The energy distance of the EDF and the EDF of the ascending sample `sorted`:
    /// `2 * integral (F - G)^2 dx`, the square of the distance `scipy.stats.energy_distance`
    /// returns.
    ///
    /// A compressed EDF is taken as linear between its knots. The square root of the energy
    /// distance is a distance of distribution functions, so the error of that choice is
    /// bounded: the square root of the exact value differs from the one of `value` by at
    /// most the square root of `bound_squared`.
    ///
    /// # Panics
    ///
    /// If `sorted` is empty.
    #[must_use]
    pub fn energy(&self, sorted: &[f64]) -> Energy {
        assert!(!sorted.is_empty(), "a statistic of no values");
        let (n, m) = (self.size() as f64, sorted.len() as f64);
        let knots = &self.values;
        // the EDF at the knot `j` (from 1; 0 before the first knot)
        let mut cumulative = Vec::with_capacity(knots.len() + 1);
        cumulative.push(0.0);
        let mut sum = 0u64;
        for count in &self.counts {
            sum += count;
            cumulative.push(sum as f64 / n);
        }
        // the EDF just before `x`, which is above the knot `j - 1` and at most the knot `j`
        let before = |j: usize, x: f64| -> f64 {
            if self.exact || j == 0 || j == knots.len() {
                return cumulative[j];
            }
            let (a, b) = (knots[j - 1], knots[j]);
            cumulative[j] + (cumulative[j + 1] - cumulative[j]) * ((x - a) / (b - a))
        };
        let mut integral = 0.0;
        // the knots and the values of the sample passed so far
        let (mut j, mut i) = (0, 0);
        let mut x = knots[0].min(sorted[0]);
        loop {
            // pass every knot and value at `x`: the functions from `x` on
            while j < knots.len() && knots[j] <= x {
                j += 1;
            }
            while i < sorted.len() && sorted[i] <= x {
                i += 1;
            }
            let next = match (knots.get(j), sorted.get(i)) {
                (Some(a), Some(b)) => a.min(*b),
                (Some(a), None) => *a,
                (None, Some(b)) => *b,
                (None, None) => break,
            };
            let g = i as f64 / m;
            // the EDF at `x` is exact (a knot, or constant or linear from the knot before)
            let left = if self.exact || j == 0 || j == knots.len() || knots[j - 1] == x {
                cumulative[j]
            } else {
                before(j, x)
            };
            let right = before(j, next);
            let (a0, a1) = (left - g, right - g);
            integral += (next - x) * (a0 * a0 + a0 * a1 + a1 * a1) / 3.0;
            x = next;
        }
        let bound_squared = if self.exact {
            0.0
        } else {
            2.0 * knots
                .windows(2)
                .zip(self.counts.iter().skip(1))
                .map(|(w, count)| {
                    let step = *count as f64 / n;
                    (w[1] - w[0]) * step * step
                })
                .sum::<f64>()
        };
        Energy {
            value: 2.0 * integral,
            bound_squared,
        }
    }
}

/// The values in ascending order.
///
/// # Panics
///
/// If a value is no number.
#[must_use]
pub fn sorted(values: &[f64]) -> Vec<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable_by(|a, b| a.partial_cmp(b).expect("a number"));
    sorted
}

/// The ascending values of two ascending slices.
#[must_use]
pub fn merge(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut merged = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            merged.push(a[i]);
            i += 1;
        } else {
            merged.push(b[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&a[i..]);
    merged.extend_from_slice(&b[j..]);
    merged
}

/// The statistic of Kolmogorov and Smirnov of two ascending samples.
///
/// # Panics
///
/// If a sample is empty.
#[must_use]
pub fn ks_statistic(a: &[f64], b: &[f64]) -> f64 {
    Edf::new(a, 0).ks(b).lower
}

/// The energy distance of two ascending samples in one dimension, `2 * integral (F - G)^2`.
///
/// # Panics
///
/// If a sample is empty.
#[must_use]
pub fn energy_distance(a: &[f64], b: &[f64]) -> f64 {
    Edf::new(a, 0).energy(b).value
}

/// The probability that the statistic of Kolmogorov and Smirnov of two samples of the size
/// `n` of one continuous distribution is `k / n` at least (Gnedenko and Korolyuk 1951):
/// `2 sum_j (-1)^(j-1) C(2n, n - jk) / C(2n, n)`, exact.
#[must_use]
pub fn ks_p_exact(k: u64, n: u64) -> f64 {
    // two samples of one continuous distribution differ by 1 / n at least
    if k <= 1 {
        return 1.0;
    }
    if k > n {
        return 0.0;
    }
    // C(2n, n - i) / C(2n, n) = prod_{h = 1 ..= i} (n - h + 1) / (n + h), by its logarithm
    let mut log_ratio = 0.0f64;
    let mut done = 0u64;
    let mut sum = 0.0f64;
    let mut sign = 1.0;
    let mut j = 1;
    while j * k <= n {
        while done < j * k {
            done += 1;
            log_ratio += ((n - done + 1) as f64 / (n + done) as f64).ln();
        }
        let term = log_ratio.exp();
        sum += sign * term;
        if term < 1e-17 * sum.abs() {
            break;
        }
        sign = -sign;
        j += 1;
    }
    (2.0 * sum).clamp(0.0, 1.0)
}

/// The survival function of the limit distribution of Kolmogorov:
/// `2 sum_j (-1)^(j-1) exp(-2 j^2 lambda^2)`.
#[must_use]
pub fn kolmogorov(lambda: f64) -> f64 {
    if lambda <= 0.0 {
        return 1.0;
    }
    if lambda < 1.0 {
        // the same function by the transformation of the theta function, which converges
        // fast for a small argument
        let factor = (std::f64::consts::TAU).sqrt() / lambda;
        let exponent = -std::f64::consts::PI * std::f64::consts::PI / (8.0 * lambda * lambda);
        let sum: f64 = (1..=8)
            .map(|j| {
                let odd = (2 * j - 1) as f64;
                (odd * odd * exponent).exp()
            })
            .sum();
        return (1.0 - factor * sum).clamp(0.0, 1.0);
    }
    let mut sum = 0.0;
    let mut sign = 1.0;
    for j in 1..=100 {
        let j = j as f64;
        let term = (-2.0 * j * j * lambda * lambda).exp();
        sum += sign * term;
        if term < 1e-17 * sum {
            break;
        }
        sign = -sign;
    }
    (2.0 * sum).clamp(0.0, 1.0)
}

/// How a p-value of the statistic of Kolmogorov and Smirnov was computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PValueMethod {
    /// The exact distribution of two samples of one size.
    Exact,
    /// The limit distribution of Kolmogorov, for samples of two sizes.
    Asymptotic,
}

/// The method [`ks_p_value`] uses for samples of the sizes `n` and `m`.
#[must_use]
pub fn ks_p_method(n: usize, m: usize) -> PValueMethod {
    if n == m {
        PValueMethod::Exact
    } else {
        PValueMethod::Asymptotic
    }
}

/// The probability that the statistic of Kolmogorov and Smirnov of two samples of the sizes
/// `n` and `m` of one continuous distribution is `d` at least: exact for equal sizes, the
/// limit distribution of Kolmogorov at `sqrt(n m / (n + m)) d` for unequal ones. With ties
/// the statistic is stochastically smaller, so the probability is an upper bound.
#[must_use]
pub fn ks_p_value(d: f64, n: usize, m: usize) -> f64 {
    if n == 0 || m == 0 || d.is_nan() {
        return 1.0;
    }
    if n == m {
        // the statistic is a multiple of 1 / n
        ks_p_exact((d * n as f64).round() as u64, n as u64)
    } else {
        let (n, m) = (n as f64, m as f64);
        kolmogorov((n * m / (n + m)).sqrt() * d)
    }
}

/// The adjusted p-values of the procedure of Holm (1979), in the order of `p_values`: the
/// p-value of the rank `i` (from 1, ascending) of `m` is the largest of
/// `min(1, (m - j + 1) p_(j))` over the ranks `j <= i`. The hypotheses whose adjusted
/// p-value is below a level are rejected with the family-wise error rate of that level,
/// whatever the dependence of the tests.
#[must_use]
pub fn holm(p_values: &[f64]) -> Vec<f64> {
    let m = p_values.len();
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|a, b| {
        p_values[*a]
            .partial_cmp(&p_values[*b])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(b))
    });
    let mut adjusted = vec![1.0; m];
    let mut largest = 0.0f64;
    for (rank, index) in order.into_iter().enumerate() {
        largest = largest.max(((m - rank) as f64 * p_values[index]).min(1.0));
        adjusted[index] = largest;
    }
    adjusted
}

/// The smallest size from which the two-sample inequality of Dvoretzky, Kiefer and
/// Wolfowitz holds with the constant 2 for samples of one size (Wei and Dudley 2012).
pub const DKW_MIN_SIZE: usize = 458;

/// The size `n` at which `tests` statistics of Kolmogorov and Smirnov of two independent
/// samples of the size `n` of one distribution are all at most `tolerance` with the
/// probability `1 - alpha` at least: `max(458, ceil(ln(2 tests / alpha) / tolerance^2))`,
/// made even. It follows from `P(D > x) <= 2 exp(-n x^2)` and the union bound over the
/// tests.
///
/// # Errors
///
/// For no test, or a tolerance or a level outside of 0 to 1.
pub fn sample_size(tests: usize, tolerance: f64, alpha: f64) -> Result<usize, Error> {
    check_tolerance(tolerance)?;
    check_alpha(alpha)?;
    if tests == 0 {
        return Err(Error::invalid("a sample size of no test"));
    }
    let size = ((2.0 * tests as f64 / alpha).ln() / (tolerance * tolerance)).ceil();
    if size > 1e9 {
        return Err(Error::invalid(format!(
            "the tolerance {tolerance} needs more than 1e9 replicates"
        )));
    }
    let size = (size as usize).max(DKW_MIN_SIZE);
    Ok(size + size % 2)
}

pub(crate) fn check_alpha(alpha: f64) -> Result<(), Error> {
    if !(alpha > 0.0 && alpha < 1.0) {
        return Err(Error::invalid("a significance level is between 0 and 1"));
    }
    Ok(())
}

pub(crate) fn check_tolerance(tolerance: f64) -> Result<(), Error> {
    if !(tolerance > 0.0 && tolerance < 1.0) {
        return Err(Error::invalid(
            "a tolerance of a distribution function is between 0 and 1",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Stream;

    fn normal(n: usize, seed: u64, shift: f64, scale: f64) -> Vec<f64> {
        let mut stream = Stream::new(seed);
        sorted(
            &(0..n)
                .map(|_| shift + scale * stream.normal())
                .collect::<Vec<_>>(),
        )
    }

    fn counts(n: usize, seed: u64, levels: u64) -> Vec<f64> {
        let mut stream = Stream::new(seed);
        sorted(
            &(0..n)
                .map(|_| stream.below(levels) as f64)
                .collect::<Vec<_>>(),
        )
    }

    /// The statistic by its definition: the largest difference at every value of both.
    fn ks_direct(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .chain(b)
            .map(|x| {
                (count_le(a, *x) as f64 / a.len() as f64 - count_le(b, *x) as f64 / b.len() as f64)
                    .abs()
            })
            .fold(0.0, f64::max)
    }

    /// The energy distance by its definition: `2 E|X - Y| - E|X - X'| - E|Y - Y'|`.
    fn energy_direct(a: &[f64], b: &[f64]) -> f64 {
        let mean = |x: &[f64], y: &[f64]| {
            x.iter()
                .map(|u| y.iter().map(|v| (u - v).abs()).sum::<f64>())
                .sum::<f64>()
                / (x.len() * y.len()) as f64
        };
        2.0 * mean(a, b) - mean(a, a) - mean(b, b)
    }

    #[test]
    fn an_exact_edf_holds_the_values_with_their_counts() {
        let edf = Edf::new(&[1.0, 1.0, 2.0, 5.0, 5.0, 5.0], 10);
        assert_eq!(edf.values, [1.0, 2.0, 5.0]);
        assert_eq!(edf.counts, [2, 1, 3]);
        assert!(edf.exact);
        assert_eq!(edf.size(), 6);
        assert_eq!(edf.resolution(), 0.0);
        assert_eq!(edf.at(0.0), 0.0);
        assert_eq!(edf.at(1.5), 2.0 / 6.0);
        assert_eq!(edf.at(9.0), 1.0);
        edf.validate().unwrap();
    }

    #[test]
    fn a_compressed_edf_is_exact_at_its_knots() {
        let values = normal(1000, 1, 0.0, 1.0);
        let edf = Edf::new(&values, 50);
        assert!(!edf.exact);
        assert_eq!(edf.values.len(), 51);
        assert_eq!(edf.values[0], values[0]);
        assert_eq!(*edf.values.last().unwrap(), values[999]);
        assert_eq!(edf.size(), 1000);
        assert_eq!(edf.resolution(), 19.0 / 1000.0);
        for knot in &edf.values {
            assert_eq!(edf.at(*knot), count_le(&values, *knot) as f64 / 1000.0);
        }
        // values with ties: fewer knots, still exact at each
        let tied = counts(1000, 2, 300);
        let edf = Edf::new(&tied, 50);
        assert!(!edf.exact && edf.values.len() <= 51);
        for knot in &edf.values {
            assert_eq!(edf.at(*knot), count_le(&tied, *knot) as f64 / 1000.0);
        }
        // few distinct values: exact
        assert!(Edf::new(&counts(1000, 2, 40), 50).exact);
        assert!(Edf::new(&values, 0).exact);
    }

    #[test]
    fn the_statistic_agrees_with_its_definition() {
        for (a, b) in [
            (normal(200, 1, 0.0, 1.0), normal(300, 2, 0.3, 1.0)),
            (counts(200, 3, 7), counts(150, 4, 9)),
            (counts(50, 5, 3), normal(60, 6, 1.0, 1.0)),
            (vec![1.0; 20], vec![1.0; 30]),
            (vec![1.0; 20], vec![2.0; 30]),
            (vec![2.0; 20], vec![1.0; 30]),
        ] {
            let expected = ks_direct(&a, &b);
            let statistic = Edf::new(&a, 0).ks(&b);
            assert!((statistic.lower - expected).abs() < 1e-15, "{expected}");
            assert_eq!(statistic.lower, statistic.upper);
            assert!((ks_statistic(&b, &a) - expected).abs() < 1e-15);
        }
    }

    #[test]
    fn the_bounds_of_a_compressed_edf_hold_the_statistic() {
        for seed in 0..20 {
            let a = normal(2000, seed, 0.0, 1.0);
            let b = normal(2000, seed + 100, 0.05 * (seed % 3) as f64, 1.0);
            let exact = ks_direct(&a, &b);
            for knots in [10, 50, 200] {
                let edf = Edf::new(&a, knots);
                let statistic = edf.ks(&b);
                assert!(statistic.lower <= exact + 1e-15 && exact <= statistic.upper + 1e-15);
                // the bounds are apart by the uncertainty of the function and of the sample
                // between two knots
                assert!(statistic.upper - statistic.lower <= 2.0 * edf.resolution() + 0.02);
            }
            // with ties
            let a = counts(3000, seed, 500);
            let b = counts(3000, seed + 100, 520);
            let exact = ks_direct(&a, &b);
            let statistic = Edf::new(&a, 100).ks(&b);
            assert!(statistic.lower <= exact + 1e-15 && exact <= statistic.upper + 1e-15);
        }
    }

    #[test]
    fn the_exact_probability_counts_the_orders_of_small_samples() {
        // two samples of the size 2: the 6 orders have the statistic 1 twice
        assert!((ks_p_exact(2, 2) - 1.0 / 3.0).abs() < 1e-15);
        assert_eq!(ks_p_exact(1, 2), 1.0);
        assert_eq!(ks_p_exact(1, 1), 1.0);
        assert_eq!(ks_p_exact(0, 5), 1.0);
        // the size 3: of 20 orders 2 have the statistic 1 and 10 the statistic 2/3 at least
        assert!((ks_p_exact(3, 3) - 0.1).abs() < 1e-15);
        assert!((ks_p_exact(2, 3) - 0.6).abs() < 1e-15);
        // decreasing in the statistic
        let p: Vec<f64> = (0..=500).map(|k| ks_p_exact(k, 500)).collect();
        assert!(p.windows(2).all(|w| w[0] >= w[1] - 1e-12));
        // the inequality of Wei and Dudley from the size 458 on
        for n in [458u64, 1000, 3048] {
            for k in 1..n {
                let d = k as f64 / n as f64;
                assert!(ks_p_exact(k, n) <= 2.0 * (-(n as f64) * d * d).exp() * (1.0 + 1e-9));
            }
        }
    }

    #[test]
    fn the_limit_distribution_is_one_function_in_both_forms() {
        // values of the distribution of Kolmogorov
        assert!((kolmogorov(1.0) - 0.269_999_671_677_355_6).abs() < 1e-12);
        assert!((kolmogorov(0.5) - 0.963_945_243_664_875_5).abs() < 1e-12);
        assert!((kolmogorov(2.0) - 6.709_252_557_796_953e-4).abs() < 1e-15);
        assert_eq!(kolmogorov(0.0), 1.0);
        assert!(kolmogorov(0.1) > 1.0 - 1e-12);
        // the exact probability approaches it
        let n = 5000u64;
        for k in [50u64, 100, 150] {
            let lambda = (n as f64 / 2.0).sqrt() * k as f64 / n as f64;
            let (exact, limit) = (ks_p_exact(k, n), kolmogorov(lambda));
            assert!(
                (exact - limit).abs() < 0.03 * limit + 1e-3,
                "{exact} {limit}"
            );
        }
        assert_eq!(ks_p_method(5, 5), PValueMethod::Exact);
        assert_eq!(ks_p_method(5, 6), PValueMethod::Asymptotic);
    }

    #[test]
    fn the_energy_distance_agrees_with_its_definition() {
        for (a, b) in [
            (normal(200, 1, 0.0, 1.0), normal(300, 2, 0.3, 2.0)),
            (counts(200, 3, 7), counts(150, 4, 9)),
            (counts(50, 5, 3), normal(60, 6, 1.0, 1.0)),
            (vec![1.0; 20], vec![2.5; 30]),
        ] {
            let expected = energy_direct(&a, &b);
            let energy = Edf::new(&a, 0).energy(&b);
            assert!((energy.value - expected).abs() < 1e-12, "{expected}");
            assert_eq!(energy.bound_squared, 0.0);
            assert!((energy_distance(&b, &a) - expected).abs() < 1e-12);
        }
        assert_eq!(energy_distance(&[1.0, 2.0], &[1.0, 2.0]), 0.0);
    }

    #[test]
    fn the_energy_distance_of_a_compressed_edf_is_within_its_bound() {
        for seed in 0..10 {
            let a = normal(2000, seed, 0.0, 1.0);
            let b = normal(2000, seed + 50, 0.1 * (seed % 3) as f64, 1.0);
            let exact = energy_distance(&a, &b);
            for knots in [20, 200] {
                let energy = Edf::new(&a, knots).energy(&b);
                let error = (energy.value.sqrt() - exact.sqrt()).abs();
                assert!(error <= energy.bound_squared.sqrt(), "{error}");
                assert!(energy.bound_squared > 0.0);
            }
            // 200 knots: the estimate is close, far inside its bound
            let energy = Edf::new(&a, 200).energy(&b);
            assert!((energy.value - exact).abs() < 0.1 * exact, "{exact}");
        }
    }

    #[test]
    fn the_procedure_of_holm_adjusts_in_the_order_of_the_p_values() {
        let adjusted = holm(&[0.01, 0.04, 0.03]);
        for (a, b) in adjusted.iter().zip([0.03, 0.06, 0.06]) {
            assert!((a - b).abs() < 1e-15);
        }
        assert_eq!(holm(&[0.5, 0.9]), [1.0, 1.0]);
        assert_eq!(holm(&[0.2]), [0.2]);
        assert!(holm(&[]).is_empty());
        // the smallest adjusted p-value is the one of Bonferroni
        let p = [0.001, 0.2, 0.0004, 0.9];
        let adjusted = holm(&p);
        assert!((adjusted[2] - 0.0016).abs() < 1e-15);
        assert!((adjusted[0] - 0.003).abs() < 1e-15);
    }

    #[test]
    fn the_sample_size_follows_from_the_tolerance() {
        assert_eq!(sample_size(51, 0.05, 0.05).unwrap(), 3050);
        assert_eq!(sample_size(1734, 0.05, 0.05).unwrap(), 4460);
        assert_eq!(sample_size(1, 0.5, 0.05).unwrap(), DKW_MIN_SIZE);
        // at that size the exact probability of a difference above the tolerance, over the
        // tests, is below the level
        let n = sample_size(51, 0.05, 0.05).unwrap() as u64;
        let k = (0.05 * n as f64).floor() as u64 + 1;
        assert!(51.0 * ks_p_exact(k, n) <= 0.05);
        assert!(sample_size(0, 0.05, 0.05).is_err());
        assert!(sample_size(1, 0.0, 0.05).is_err());
        assert!(sample_size(1, 0.05, 1.0).is_err());
        assert!(sample_size(1, 1e-6, 0.05).is_err());
    }
}
