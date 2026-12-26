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

/// Calls `$wide`, the function `$inline` compiled for the wide vectors of the processor
/// (AVX2 on x86-64), where the processor has them, and `$inline` itself elsewhere.
///
/// Both do the same operations on the same numbers in the same order, one number or several
/// at once: the results are equal to the bit. `$inline` is `#[inline(always)]`, so that its
/// body is compiled a second time within `$wide`.
macro_rules! dispatch {
    ($wide:ident($($argument:expr),*), $inline:ident) => {{
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor has the feature the function is compiled for
            return unsafe { $wide($($argument),*) };
        }
        $inline($($argument),*)
    }};
}
pub(crate) use dispatch;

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
    dispatch!(ecf_wide(values, final_value, count), ecf_inline)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn ecf_wide(values: &[f64], final_value: f64, count: usize) -> Vec<f64> {
    ecf_inline(values, final_value, count)
}

#[inline(always)]
fn ecf_inline(values: &[f64], final_value: f64, count: usize) -> Vec<f64> {
    let width = 2 * count;
    let step = step(final_value, count);
    let mut sums = vec![0.0; width];
    let mut block = vec![0.0; BLOCK.min(values.len()) * width];
    for chunk in values.chunks(BLOCK) {
        rows(chunk, step, width, &mut block);
        for row in block.chunks_exact(width).take(chunk.len()) {
            add(&mut sums, row);
        }
    }
    let n = values.len() as f64;
    for sum in &mut sums {
        *sum /= n;
    }
    sums
}

/// The values whose evaluations are computed before they are summed: their rows fit the
/// first cache of a processor.
const BLOCK: usize = 16;

/// The values whose powers advance together. The powers of one value are a chain in which
/// every product waits for the one before: the chains of several values overlap, in the
/// lanes of a vector where the processor has them.
const LANES: usize = 4;

/// The evaluations of every value, a row of `width` numbers (real and imaginary parts
/// interleaved) per value: the powers of `exp(i x step)`.
#[inline(always)]
pub(crate) fn rows(values: &[f64], step: f64, width: usize, rows: &mut [f64]) {
    let (values, rest) = values.as_chunks::<LANES>();
    let mut rows = rows.chunks_exact_mut(width);
    for x in values {
        let (mut sin, mut cos) = ([0.0; LANES], [0.0; LANES]);
        for lane in 0..LANES {
            (sin[lane], cos[lane]) = (x[lane] * step).sin_cos();
        }
        let (mut re, mut im) = ([1.0; LANES], [0.0; LANES]);
        let (Some(a), Some(b), Some(c), Some(d)) =
            (rows.next(), rows.next(), rows.next(), rows.next())
        else {
            unreachable!("a row for every value");
        };
        let pairs = (a.as_chunks_mut::<2>().0.iter_mut())
            .zip(b.as_chunks_mut::<2>().0)
            .zip(c.as_chunks_mut::<2>().0)
            .zip(d.as_chunks_mut::<2>().0);
        for (((a, b), c), d) in pairs {
            (*a, *b, *c, *d) = (
                [re[0], im[0]],
                [re[1], im[1]],
                [re[2], im[2]],
                [re[3], im[3]],
            );
            for lane in 0..LANES {
                (re[lane], im[lane]) = (
                    re[lane] * cos[lane] - im[lane] * sin[lane],
                    re[lane] * sin[lane] + im[lane] * cos[lane],
                );
            }
        }
    }
    for (x, row) in rest.iter().zip(rows) {
        let (sin, cos) = (x * step).sin_cos();
        let (mut re, mut im) = (1.0, 0.0);
        for pair in row.as_chunks_mut::<2>().0 {
            *pair = [re, im];
            (re, im) = (re * cos - im * sin, re * sin + im * cos);
        }
    }
}

/// The powers of `exp(i x step)` of values, tile after tile of the evaluations: the rotation
/// of every value and the power its next tile begins with.
#[derive(Debug, Clone)]
pub(crate) struct Powers {
    sin: Vec<f64>,
    cos: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
}

impl Powers {
    /// The powers of the values, before the first tile.
    #[inline(always)]
    pub(crate) fn new(values: &[f64], step: f64) -> Self {
        let (sin, cos) = values.iter().map(|x| (x * step).sin_cos()).unzip();
        Self {
            sin,
            cos,
            re: vec![1.0; values.len()],
            im: vec![0.0; values.len()],
        }
    }

    /// Writes the next `W / 2` evaluations (real and imaginary parts interleaved) of the
    /// values from `first` on, a row per value, and advances these values by them. The
    /// numbers are the ones of [`rows`].
    ///
    /// It is a function of its own and not a part of its caller: only so the compiler knows
    /// that the rows are no part of the powers, and advances the lanes together.
    #[inline(never)]
    pub(crate) fn advance<const W: usize>(&mut self, first: usize, rows: &mut [[f64; W]]) {
        self.advance_inline(first, rows);
    }

    /// [`Self::advance`] with wide vectors.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline(never)]
    pub(crate) fn advance_wide<const W: usize>(&mut self, first: usize, rows: &mut [[f64; W]]) {
        self.advance_inline(first, rows);
    }

    #[inline(always)]
    fn advance_inline<const W: usize>(&mut self, first: usize, rows: &mut [[f64; W]]) {
        let range = first..first + rows.len();
        let (sin, sin_rest) = self.sin[range.clone()].as_chunks::<LANES>();
        let (cos, cos_rest) = self.cos[range.clone()].as_chunks::<LANES>();
        let (re, re_rest) = self.re[range.clone()].as_chunks_mut::<LANES>();
        let (im, im_rest) = self.im[range].as_chunks_mut::<LANES>();
        let (rows, rows_rest) = rows.as_chunks_mut::<LANES>();
        for ((((sin, cos), re), im), [a, b, c, d]) in sin.iter().zip(cos).zip(re).zip(im).zip(rows)
        {
            let pairs = (a.as_chunks_mut::<2>().0.iter_mut())
                .zip(b.as_chunks_mut::<2>().0)
                .zip(c.as_chunks_mut::<2>().0)
                .zip(d.as_chunks_mut::<2>().0);
            for (((a, b), c), d) in pairs {
                (*a, *b, *c, *d) = (
                    [re[0], im[0]],
                    [re[1], im[1]],
                    [re[2], im[2]],
                    [re[3], im[3]],
                );
                for lane in 0..LANES {
                    (re[lane], im[lane]) = (
                        re[lane] * cos[lane] - im[lane] * sin[lane],
                        re[lane] * sin[lane] + im[lane] * cos[lane],
                    );
                }
            }
        }
        for ((((sin, cos), re), im), row) in (sin_rest.iter())
            .zip(cos_rest)
            .zip(re_rest)
            .zip(im_rest)
            .zip(rows_rest)
        {
            for pair in row.as_chunks_mut::<2>().0 {
                *pair = [*re, *im];
                (*re, *im) = (*re * cos - *im * sin, *re * sin + *im * cos);
            }
        }
    }
}

/// Adds the row `row` to `sums`, number by number.
#[inline(always)]
pub(crate) fn add(sums: &mut [f64], row: &[f64]) {
    for (sum, value) in sums.iter_mut().zip(row) {
        *sum += value;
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

    /// The ECF with the powers of one value after the other and a sum per value: what the
    /// lanes, the blocks and the wide vectors must give to the bit.
    fn one_by_one(values: &[f64], final_value: f64, count: usize) -> Vec<f64> {
        let step = step(final_value, count);
        let mut sums = vec![0.0; 2 * count];
        for x in values {
            let (sin, cos) = (x * step).sin_cos();
            let (mut re, mut im) = (1.0, 0.0);
            for pair in sums.as_chunks_mut::<2>().0 {
                pair[0] += re;
                pair[1] += im;
                (re, im) = (re * cos - im * sin, re * sin + im * cos);
            }
        }
        sums.iter().map(|sum| sum / values.len() as f64).collect()
    }

    #[test]
    fn the_lanes_and_the_wide_vectors_change_no_bit() {
        let mut stream = crate::rng::Stream::new(5);
        // sizes which are no multiple of the lanes or of a block
        for n in [1, 3, 4, 15, 16, 17, 63, 1001] {
            let values: Vec<f64> = (0..n).map(|_| 50.0 + 7.0 * stream.normal()).collect();
            let last = final_value(mean_stdev(&values).1.max(1.0), 5.0);
            let expected = one_by_one(&values, last, 100);
            assert_eq!(ecf(&values, last, 100), expected, "{n}");
            assert_eq!(ecf_inline(&values, last, 100), expected, "{n}");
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
