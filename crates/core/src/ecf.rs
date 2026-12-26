//! The empirical characteristic function of a sample of a variable at a time.
//!
//! The ECF of the values `x_1, ..., x_n` at the transform variable `tau` is the mean of
//! `exp(i x_j tau)`. It is evaluated at `count` evenly spaced values of `tau` from 0 to
//! `2 pi periods / sigma`, with `sigma` the standard deviation of the values: the amplitude of
//! a characteristic function oscillates on the scale of `1 / sigma`, so the domain covers
//! `periods` of them whatever the scale of the variable.

/// The evaluation of an ECF.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EcfOptions {
    /// The number of evaluations of the transform variable.
    pub count: usize,
    /// The number of periods of the domain.
    pub periods: f64,
}

impl Default for EcfOptions {
    /// 100 evaluations over 5 periods, the defaults of `libSSR`. The publication used 3
    /// periods.
    fn default() -> Self {
        Self {
            count: 100,
            periods: 5.0,
        }
    }
}

/// The mean and the standard deviation (of the population) of the values.
#[must_use]
pub fn mean_stdev(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let variance = values.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
    (mean, variance.sqrt())
}

/// The final value of the transform variable for values of the standard deviation `stdev`:
/// `2 pi periods / stdev`, and 1 for values without variance.
#[must_use]
pub fn final_value(stdev: f64, periods: f64) -> f64 {
    if stdev == 0.0 {
        1.0
    } else {
        std::f64::consts::TAU * periods / stdev
    }
}

/// The ECF of `values` at the `count` evenly spaced transform variable values from 0 to
/// `final_value`: the real and the imaginary part of every evaluation, interleaved.
///
/// The evaluations of one value are the powers of `exp(i x step)`, so a value costs one sine
/// and cosine and a complex product per evaluation. The rounding of the products grows with
/// the count to a few units of `count * 1e-16`. A phase `x step` far above 1, which a domain
/// of a much smaller scale than the values gives, is itself only exact to its rounding, as
/// with any evaluation in doubles.
#[must_use]
pub fn ecf(values: &[f64], final_value: f64, count: usize) -> Vec<f64> {
    let mut sums = vec![0.0; 2 * count];
    accumulate(values.iter().copied(), final_value, count, &mut sums);
    let n = values.len() as f64;
    for sum in &mut sums {
        *sum /= n;
    }
    sums
}

/// Adds the evaluations of every value to `sums` (real and imaginary parts interleaved).
pub(crate) fn accumulate(
    values: impl Iterator<Item = f64>,
    final_value: f64,
    count: usize,
    sums: &mut [f64],
) {
    let step = step(final_value, count);
    for x in values {
        let (sin, cos) = (x * step).sin_cos();
        let (mut re, mut im) = (1.0, 0.0);
        for pair in sums.as_chunks_mut::<2>().0 {
            pair[0] += re;
            pair[1] += im;
            (re, im) = (re * cos - im * sin, re * sin + im * cos);
        }
    }
}

/// The distance of two neighbours of the evaluations.
pub(crate) fn step(final_value: f64, count: usize) -> f64 {
    if count > 1 {
        final_value / (count - 1) as f64
    } else {
        0.0
    }
}

/// The error of two ECFs of the same evaluations: their largest distance.
///
/// # Panics
///
/// If the ECFs differ in their length.
#[must_use]
pub fn compare(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "ECFs of different evaluations");
    a.as_chunks::<2>()
        .0
        .iter()
        .zip(b.as_chunks::<2>().0.iter())
        .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ECF as its definition: a sine and a cosine per value and evaluation.
    fn direct(values: &[f64], final_value: f64, count: usize) -> Vec<f64> {
        let mut out = Vec::new();
        for k in 0..count {
            let tau = step(final_value, count) * k as f64;
            let n = values.len() as f64;
            out.push(values.iter().map(|x| (x * tau).cos()).sum::<f64>() / n);
            out.push(values.iter().map(|x| (x * tau).sin()).sum::<f64>() / n);
        }
        out
    }

    #[test]
    fn the_recurrence_agrees_with_the_definition() {
        let mut stream = crate::rng::Stream::new(3);
        let values: Vec<f64> = (0..500).map(|_| 1e4 + 300.0 * stream.normal()).collect();
        let (_, stdev) = mean_stdev(&values);
        for count in [1, 2, 100, 1000] {
            let last = final_value(stdev, 5.0);
            let fast = ecf(&values, last, count);
            let slow = direct(&values, last, count);
            assert!(compare(&fast, &slow) < 1e-11, "{}", compare(&fast, &slow));
        }
    }

    #[test]
    fn the_ecf_starts_at_one_and_is_bounded() {
        let values = [1.0, 2.0, 4.0, 8.0];
        let (mean, stdev) = mean_stdev(&values);
        assert_eq!(mean, 3.75);
        let e = ecf(&values, final_value(stdev, 3.0), 50);
        assert_eq!(e[..2], [1.0, 0.0]);
        assert!(e.chunks(2).all(|c| c[0].hypot(c[1]) <= 1.0 + 1e-12));
        assert_eq!(compare(&e, &e), 0.0);
        assert_eq!(final_value(0.0, 3.0), 1.0);
    }
}
