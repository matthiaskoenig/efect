//! The power law of the EFECT error over the size of a sample.
//!
//! The error of the test for reproducibility decreases with the size `n` of the sample as
//! `a n^b` (with `b` near -1/2). A fit of the sizes tested so far predicts the size a
//! threshold of the error needs.

/// A power law `a n^b`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerLaw {
    /// The factor.
    pub a: f64,
    /// The exponent.
    pub b: f64,
}

impl PowerLaw {
    /// The least squares fit of the logarithms of the points `(n, y)`; `None` for fewer than
    /// two distinct sizes or a value which is not positive.
    #[must_use]
    pub fn fit(points: &[(f64, f64)]) -> Option<Self> {
        if points.len() < 2 || points.iter().any(|(n, y)| !(*n > 0.0 && *y > 0.0)) {
            return None;
        }
        let count = points.len() as f64;
        let logs: Vec<(f64, f64)> = points.iter().map(|(n, y)| (n.ln(), y.ln())).collect();
        let mean_x = logs.iter().map(|p| p.0).sum::<f64>() / count;
        let mean_y = logs.iter().map(|p| p.1).sum::<f64>() / count;
        let sxx: f64 = logs.iter().map(|p| (p.0 - mean_x) * (p.0 - mean_x)).sum();
        let sxy: f64 = logs.iter().map(|p| (p.0 - mean_x) * (p.1 - mean_y)).sum();
        if sxx == 0.0 {
            return None;
        }
        let b = sxy / sxx;
        let law = Self {
            a: (mean_y - b * mean_x).exp(),
            b,
        };
        (law.a.is_finite() && law.b.is_finite()).then_some(law)
    }

    /// The value at the size `n`.
    #[must_use]
    pub fn at(&self, n: f64) -> f64 {
        self.a * n.powf(self.b)
    }

    /// The size at which the law reaches `y`; `None` for a law which does not decrease.
    #[must_use]
    pub fn size_for(&self, y: f64) -> Option<f64> {
        if self.b >= 0.0 || y <= 0.0 {
            return None;
        }
        let n = (y / self.a).powf(1.0 / self.b);
        n.is_finite().then_some(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_power_law_is_recovered() {
        let points: Vec<(f64, f64)> = [100.0f64, 200.0, 400.0, 800.0]
            .iter()
            .map(|n| (*n, 2.0 * n.powf(-0.5)))
            .collect();
        let law = PowerLaw::fit(&points).unwrap();
        assert!((law.a - 2.0).abs() < 1e-9 && (law.b + 0.5).abs() < 1e-12);
        assert!((law.size_for(0.05).unwrap() - 1600.0).abs() < 1e-6);
        assert!((law.at(1600.0) - 0.05).abs() < 1e-12);
        assert!(PowerLaw::fit(&points[..1]).is_none());
        assert!(PowerLaw::fit(&[(1.0, 1.0), (1.0, 2.0)]).is_none());
        assert!(PowerLaw { a: 1.0, b: 0.5 }.size_for(0.1).is_none());
    }
}
