//! The test of a curator: whether an independent sample reproduces a report.
//!
//! The curator simulates a sample of twice the reported size with an implementation of
//! their own, tests it for reproducibility and compares the ECFs of a random half of it with
//! the reported ones. The null hypothesis is that the EFECT error of this comparison is
//! drawn from the distribution of the EFECT error of the curator's test for
//! reproducibility. Its probability follows from the inequality of Chebyshev for an unknown
//! mean and variance (Saw et al. 1984), and results are reproduced when it is not below the
//! significance level.

use crate::ecf;
use crate::edf::check_alpha;
use crate::reproducibility::{self, ErrorSample, SamplingOptions};
use crate::rng::Stream;
use crate::{EfectReport, Error, Sample};

/// The options of the test of a curator.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CuratorOptions {
    /// The sampling of the test for reproducibility of the curator's sample. Its ECF
    /// evaluations are the ones of the report.
    pub sampling: SamplingOptions,
    /// The significance level.
    pub alpha: f64,
}

impl Default for CuratorOptions {
    fn default() -> Self {
        Self {
            sampling: SamplingOptions::default(),
            alpha: 0.05,
        }
    }
}

/// The result of the test of a curator.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Comparison {
    /// The EFECT error of the curator's half and the report.
    pub error: f64,
    /// The time of the largest distance of the ECFs.
    pub time: f64,
    /// The variable of the largest distance of the ECFs.
    pub variable: String,
    /// The largest distance of the ECFs of every variable, in the order of the report.
    pub variable_errors: Vec<f64>,
    /// The probability that the error is drawn from the distribution of the curator's test
    /// for reproducibility.
    pub p_value: f64,
    /// The significance level.
    pub alpha: f64,
    /// Whether the report is reproduced: the probability is not below the level.
    pub reproduced: bool,
    /// The curator's test for reproducibility.
    pub reproducibility: ErrorSample,
}

/// The probability that the error `error` of a comparison is drawn from a distribution of
/// which `n` evaluations have the mean `mean` and the standard deviation `stdev` (of the
/// sample, with the divisor `n - 1`): 1 for an error below the mean, else the bound of
/// Chebyshev for an unknown mean and variance.
#[must_use]
pub fn p_value(mean: f64, stdev: f64, error: f64, n: usize) -> f64 {
    if error < mean || n == 0 {
        return 1.0;
    }
    let n = n as f64;
    let q2 = (n + 1.0) / n * stdev * stdev;
    let lambda2 = (error - mean) * (error - mean) / q2;
    let probability = ((n + 1.0) / n * ((n - 1.0) / lambda2 + 1.0)).floor() / (n + 1.0);
    // an error at the mean of a distribution without variance is no number
    if probability.is_nan() {
        1.0
    } else {
        probability.min(1.0)
    }
}

/// The largest distance of the ECFs of a random half of a curator's sample to the ECFs of a
/// report.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Distance {
    /// The EFECT error: the largest distance over the times and the variables.
    pub error: f64,
    /// The time of the largest distance.
    pub time: f64,
    /// The variable of the largest distance.
    pub variable: String,
    /// The largest distance of every variable of the report.
    pub variable_errors: Vec<f64>,
}

impl Distance {
    /// The distance of two parts of a report: of the same variables and other times.
    #[must_use]
    pub fn merge(mut self, other: Self) -> Self {
        for (a, b) in self.variable_errors.iter_mut().zip(&other.variable_errors) {
            *a = a.max(*b);
        }
        if other.error > self.error {
            (self.error, self.time, self.variable) = (other.error, other.time, other.variable);
        }
        self
    }
}

/// The sampling of the test for reproducibility of a curator: the ECF evaluations are the
/// ones of the report.
#[must_use]
pub fn sampling(report: &EfectReport, options: &CuratorOptions) -> SamplingOptions {
    SamplingOptions {
        ecf: crate::EcfOptions {
            count: report.ecf_nval.max(2),
            ..options.sampling.ecf
        },
        ..options.sampling
    }
}

/// The sample of a curator as the test takes it: the variables and times of `report` in its
/// order, the first replicates up to twice the reported sample size, rounded to the
/// significant figures of the report.
///
/// # Errors
///
/// If the sample has other variables or times than the report or is too small.
pub fn prepare(report: &EfectReport, sample: &Sample) -> Result<Sample, Error> {
    report.validate()?;
    select(
        &report.variable_names,
        &report.simulation_times,
        2 * report.sample_size,
        report.sig_figs,
        "twice the reported sample size",
        sample,
    )
}

/// The first `size` replicates of `sample` at the variables `names` and the times `times`,
/// in their order, rounded to `sig_figs` significant figures: the sample a report of these
/// variables and times is compared with. `needs` says in an error what the size is.
pub(crate) fn select(
    names: &[String],
    times: &[f64],
    size: usize,
    sig_figs: u32,
    needs: &str,
    sample: &Sample,
) -> Result<Sample, Error> {
    let variables: Vec<usize> = names
        .iter()
        .map(|name| {
            sample
                .variables()
                .iter()
                .position(|v| v == name)
                .ok_or_else(|| Error::invalid(format!("the sample has no variable {name}")))
        })
        .collect::<Result<_, _>>()?;
    let at: Vec<usize> = times
        .iter()
        .map(|time| {
            let scale = time.abs().max(1.0);
            sample
                .times()
                .iter()
                .position(|t| (t - time).abs() <= 1e-9 * scale)
                .ok_or_else(|| Error::invalid(format!("the sample has no time {time}")))
        })
        .collect::<Result<_, _>>()?;
    if sample.size() < size {
        return Err(Error::invalid(format!(
            "the sample has {} replicates, the test needs {size}: {needs}",
            sample.size()
        )));
    }
    let mut own = Sample::new(names.to_vec(), times.to_vec())?;
    let mut row = vec![0.0; at.len() * variables.len()];
    own.reserve(size);
    for replicate in 0..size {
        let mut next = 0;
        for &t in &at {
            for &v in &variables {
                row[next] = sample.cell(t, v)[replicate];
                next += 1;
            }
        }
        own.push(&row)?;
    }
    own.round(sig_figs);
    Ok(own)
}

/// The distance of a random half of `own`, a sample of [`prepare`], to `report`: the ECFs of
/// the half on the domains of the report against the reported ones. The half depends on the
/// size of the sample and the seed only, so the parts of a sample draw the same half.
///
/// # Errors
///
/// For a sample which is not the one of [`prepare`].
pub fn distance(report: &EfectReport, own: &Sample, seed: u64) -> Result<Distance, Error> {
    let size = 2 * report.sample_size;
    if own.size() != size
        || own.variables() != report.variable_names
        || own.times() != report.simulation_times
    {
        return Err(Error::invalid(
            "the sample is not the prepared sample of the report",
        ));
    }
    // a random half, from a stream of its own so the halves of the test do not repeat
    let mut stream = Stream::new(seed ^ 0x4375_7261_746f_7221);
    let half = stream.subset(size, report.sample_size, &mut Vec::new());
    // the values of the half of every cell, and the distance of their ECF to the reported one
    let n = report.variable_names.len();
    let cells: Vec<usize> = (0..own.n_cells()).collect();
    let distances = crate::map_cells(&cells, |&cell| {
        let (t, v) = (cell / n, cell % n);
        let values = own.cell(t, v);
        let values: Vec<f64> = half.iter().map(|i| values[*i as usize]).collect();
        let own = ecf::ecf(&values, report.final_value(t, v), report.ecf_nval);
        ecf::compare(&own, report.ecf(t, v))
    });
    let mut error = 0.0f64;
    let mut worst = (0, 0);
    let mut variable_errors = vec![0.0f64; n];
    for (cell, distance) in distances.into_iter().enumerate() {
        let (t, v) = (cell / n, cell % n);
        variable_errors[v] = variable_errors[v].max(distance);
        if distance > error {
            error = distance;
            worst = (t, v);
        }
    }
    Ok(Distance {
        error,
        time: report.simulation_times[worst.0],
        variable: report.variable_names[worst.1].clone(),
        variable_errors,
    })
}

/// The result of the test of a curator from its parts: the distance to the report and the
/// test for reproducibility of the curator's sample.
///
/// # Errors
///
/// For a significance level outside of 0 to 1.
pub fn decide(
    distance: Distance,
    reproducibility: ErrorSample,
    alpha: f64,
) -> Result<Comparison, Error> {
    check_alpha(alpha)?;
    let p_value = p_value(
        reproducibility.mean,
        reproducibility.sample_stdev(),
        distance.error,
        reproducibility.errors.len(),
    );
    Ok(Comparison {
        error: distance.error,
        time: distance.time,
        variable: distance.variable,
        variable_errors: distance.variable_errors,
        p_value,
        alpha,
        reproduced: p_value >= alpha,
        reproducibility,
    })
}

/// Tests whether `sample`, the curator's sample of twice the reported size at least, reproduces
/// `report`.
///
/// The first `2 * sample_size` replicates are rounded to the significant figures of the
/// report and tested for reproducibility, then a random half of them is compared with the
/// report.
///
/// # Errors
///
/// If the sample has other variables or times than the report or is too small.
pub fn compare(
    report: &EfectReport,
    sample: &Sample,
    options: &CuratorOptions,
) -> Result<Comparison, Error> {
    check_alpha(options.alpha)?;
    let own = prepare(report, sample)?;
    let reproducibility = reproducibility::sample_error(&own, &sampling(report, options))?;
    let distance = distance(report, &own, options.sampling.seed)?;
    decide(distance, reproducibility, options.alpha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EcfOptions;

    fn normal(n: usize, seed: u64, mean: f64) -> Sample {
        let mut stream = Stream::new(seed);
        let mut sample = Sample::new(vec!["x".into(), "y".into()], vec![0.0, 1.0]).unwrap();
        for _ in 0..n {
            let x = mean + stream.normal();
            sample.push(&[x, 2.0 * x, x * x, stream.normal()]).unwrap();
        }
        sample
    }

    fn report(seed: u64) -> EfectReport {
        let sample = normal(2000, seed, 3.0);
        let errors = reproducibility::sample_error(&sample, &SamplingOptions::default()).unwrap();
        EfectReport::new(
            &sample.subsample(0..1000),
            &EcfOptions::default(),
            errors.mean,
            errors.stdev,
            8,
        )
        .unwrap()
    }

    #[test]
    fn the_same_distribution_reproduces_a_report() {
        let report = report(1);
        let result = compare(&report, &normal(2000, 2, 3.0), &CuratorOptions::default()).unwrap();
        assert!(result.reproduced, "{result:?}");
        assert!(result.error < 0.15);
        assert_eq!(result.variable_errors.len(), 2);
    }

    #[test]
    fn another_distribution_does_not_reproduce_a_report() {
        let report = report(1);
        let result = compare(&report, &normal(2000, 2, 3.3), &CuratorOptions::default()).unwrap();
        assert!(!result.reproduced, "{result:?}");
        assert!(result.p_value < 0.05);
        assert!(result.error > result.reproducibility.mean);
    }

    #[test]
    fn a_sample_which_does_not_fit_is_refused() {
        let report = report(1);
        let options = CuratorOptions::default();
        assert!(compare(&report, &normal(1999, 2, 3.0), &options).is_err());
        let mut other = Sample::new(vec!["x".into()], vec![0.0, 1.0]).unwrap();
        other.push(&[1.0, 2.0]).unwrap();
        let error = compare(&report, &other, &options).unwrap_err();
        assert!(error.to_string().contains("no variable y"), "{error}");
    }

    #[test]
    fn the_p_value_follows_the_reference() {
        // libssr.pvals(0.05, 0.006, e, 300)
        assert_eq!(p_value(0.05, 0.006, 0.04, 300), 1.0);
        assert!((p_value(0.05, 0.006, 0.056, 300) - 1.0).abs() < 1e-12);
        assert!((p_value(0.05, 0.006, 0.08, 300) - 13.0 / 301.0).abs() < 1e-12);
        assert!((p_value(0.05, 0.006, 0.5, 300) - 1.0 / 301.0).abs() < 1e-12);
    }

    #[test]
    fn the_parts_of_a_sample_give_the_test_of_the_whole() {
        let report = report(1);
        let sample = normal(2000, 2, 3.0);
        let options = CuratorOptions::default();
        let whole = compare(&report, &sample, &options).unwrap();

        // the report and the sample by their times, as the workers of a page hold them
        let parts: Vec<(EfectReport, Sample)> = (0..2)
            .map(|t| {
                let part = report.part(t..t + 1);
                let own = prepare(&part, &sample.part(t..t + 1)).unwrap();
                (part, own)
            })
            .collect();
        let sampling = sampling(&report, &options);
        let mut sampler = reproducibility::Sampler::new(2000, &sampling).unwrap();
        while let Some(increment) = sampler.next() {
            let errors = parts
                .iter()
                .map(|(_, own)| {
                    reproducibility::increment_errors(own, &sampling, increment).unwrap()
                })
                .reduce(|a, b| a.iter().zip(&b).map(|(a, b)| a.max(*b)).collect())
                .unwrap();
            sampler.push(&errors).unwrap();
        }
        let distance = parts
            .iter()
            .map(|(part, own)| distance(part, own, options.sampling.seed).unwrap())
            .reduce(Distance::merge)
            .unwrap();
        let merged = decide(distance, sampler.finish().unwrap(), options.alpha).unwrap();
        assert_eq!(merged, whole);
        let reports: Vec<EfectReport> = parts.into_iter().map(|(part, _)| part).collect();
        assert_eq!(EfectReport::merge(&reports).unwrap(), report);
    }
}
