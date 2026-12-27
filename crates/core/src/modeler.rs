//! The workflow of a modeler: grow a sample until it is reproducible, then write its report.
//!
//! The sample is tested for reproducibility at increasing sizes. A size is accepted at the
//! EFECT convergence point: the mean of the EFECT error plus a number of standard deviations
//! is below a threshold (three standard deviations below 0.075 in the publication). The
//! report holds the ECFs of the first half of the accepted sample.
//!
//! The sizes follow a [`Schedule`]. The statistic of the convergence point falls as the
//! inverse square root of the size, whatever the model: the difference of the ECFs of two
//! random halves is a mean of terms with random signs. The schedule `Pilot` tests a pilot
//! sample, predicts the size from that law and confirms it with one test. The schedule
//! `Doubling` doubles a small first size and fits the exponent of the law to the sizes
//! tested so far.

use crate::fit::PowerLaw;
use crate::reproducibility::{self, ErrorSample, SamplingOptions};
use crate::{EfectReport, Error, Sample};

/// The source of the replicates of a sample: a simulator.
pub trait Source {
    /// Appends `count` replicates to `sample`, the ones after its last: a source gives the
    /// replicate of an index the same values in every call.
    ///
    /// # Errors
    ///
    /// If the replicates cannot be produced.
    fn extend(&mut self, sample: &mut Sample, count: usize) -> Result<(), Error>;
}

/// How the workflow of a modeler finds its sample size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Schedule {
    /// A pilot sample, the size which the statistic of its test predicts with the law
    /// `n^(-1/2)` and a margin, and a test which confirms it; a test which does not
    /// confirm predicts the next size in the same way.
    #[default]
    Pilot,
    /// A small first size which doubles, then the size a power law fitted to the sizes
    /// tested so far predicts.
    Doubling,
}

/// The options of the workflow of a modeler.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ModelerOptions {
    /// The sampling of the test for reproducibility.
    pub sampling: SamplingOptions,
    /// The threshold of the EFECT convergence point.
    pub threshold: f64,
    /// The number of standard deviations of the EFECT convergence point.
    pub deviations: f64,
    /// The schedule of the sizes.
    pub schedule: Schedule,
    /// The size of the pilot sample of the schedule `Pilot`.
    pub pilot_size: usize,
    /// The margin of the schedule `Pilot`: the factor of the predicted size, for the
    /// scatter of the statistic between two tests.
    pub margin: f64,
    /// The first size of the sample of the schedule `Doubling`.
    pub initial_size: usize,
    /// The factor of the next size of the schedule `Doubling` while no power law predicts
    /// one.
    pub growth: f64,
    /// The largest size of the sample.
    pub max_size: usize,
    /// The significant figures the results are rounded to.
    pub sig_figs: u32,
}

impl Default for ModelerOptions {
    fn default() -> Self {
        Self {
            sampling: SamplingOptions::default(),
            threshold: 0.075,
            deviations: 3.0,
            schedule: Schedule::Pilot,
            pilot_size: 1000,
            margin: PILOT_MARGIN,
            initial_size: 100,
            growth: 2.0,
            max_size: 100_000,
            sig_figs: 6,
        }
    }
}

/// The margin of the schedule `Pilot` by default (see `docs/validation.md`: the square of the
/// 95 % quantile of the ratio of the statistic times the square root of the size between
/// the confirming test and the pilot, measured on the examples).
pub const PILOT_MARGIN: f64 = 1.06;

/// The test for reproducibility of one size of the sample.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SizeTest {
    /// The size of the sample.
    pub size: usize,
    /// The mean of the EFECT error.
    pub mean: f64,
    /// The standard deviation of the EFECT error.
    pub stdev: f64,
    /// The number of evaluations of the EFECT error.
    pub evaluations: usize,
    /// The statistic of the convergence point: the mean plus the standard deviations.
    pub statistic: f64,
    /// Whether the size is accepted: the statistic is below the threshold.
    pub accepted: bool,
}

/// The state of the workflow: the sizes tested so far and the size to test next.
///
/// A caller which simulates by itself (a page with its own workers) drives the workflow with
/// it: simulate up to [`Modeler::next_size`], call [`Modeler::test`], repeat until the size
/// is accepted or there is no next size.
#[derive(Debug, Clone)]
pub struct Modeler {
    options: ModelerOptions,
    tests: Vec<SizeTest>,
    last: Option<ErrorSample>,
}

fn even(size: usize) -> usize {
    size + size % 2
}

impl Modeler {
    /// The workflow of the options.
    ///
    /// # Errors
    ///
    /// For options which are not usable.
    pub fn new(options: ModelerOptions) -> Result<Self, Error> {
        if !(options.threshold > 0.0 && options.threshold.is_finite()) {
            return Err(Error::invalid(
                "the threshold of the convergence point is positive",
            ));
        }
        if !(options.deviations >= 0.0 && options.deviations.is_finite()) {
            return Err(Error::invalid("the standard deviations are not negative"));
        }
        let first = match options.schedule {
            Schedule::Pilot => options.pilot_size,
            Schedule::Doubling => options.initial_size,
        };
        if first < 4 || options.max_size < first {
            return Err(Error::invalid(
                "the first size is 4 at least and the largest size not below it",
            ));
        }
        if !(options.margin >= 1.0 && options.margin.is_finite()) {
            return Err(Error::invalid(
                "the margin of the predicted size is 1 at least",
            ));
        }
        if !(options.growth > 1.0 && options.growth.is_finite()) {
            return Err(Error::invalid("the growth of the size is above 1"));
        }
        if options.sig_figs == 0 {
            return Err(Error::invalid("the significant figures are positive"));
        }
        Ok(Self {
            options,
            tests: Vec::new(),
            last: None,
        })
    }

    /// The options.
    #[must_use]
    pub fn options(&self) -> &ModelerOptions {
        &self.options
    }

    /// The sizes tested so far.
    #[must_use]
    pub fn tests(&self) -> &[SizeTest] {
        &self.tests
    }

    /// Whether the last size was accepted.
    #[must_use]
    pub fn accepted(&self) -> bool {
        self.tests.last().is_some_and(|test| test.accepted)
    }

    /// The power law of the statistic over the sizes. Of the schedule `Pilot` it is the law
    /// `n^(-1/2)` through the last test; of the schedule `Doubling` the fit of the sizes
    /// tested so far, with three sizes at least.
    #[must_use]
    pub fn power_law(&self) -> Option<PowerLaw> {
        match self.options.schedule {
            Schedule::Pilot => {
                let last = self.tests.last()?;
                let law = PowerLaw {
                    a: last.statistic * (last.size as f64).sqrt(),
                    b: -0.5,
                };
                (law.a > 0.0 && law.a.is_finite()).then_some(law)
            }
            Schedule::Doubling => {
                if self.tests.len() < 3 {
                    return None;
                }
                let points: Vec<(f64, f64)> = self
                    .tests
                    .iter()
                    .map(|test| (test.size as f64, test.statistic))
                    .collect();
                PowerLaw::fit(&points)
            }
        }
    }

    /// The size to test next: `None` once a size is accepted or the largest size was tested.
    #[must_use]
    pub fn next_size(&self) -> Option<usize> {
        let max = even(self.options.max_size);
        let Some(last) = self.tests.last() else {
            let first = match self.options.schedule {
                Schedule::Pilot => self.options.pilot_size,
                Schedule::Doubling => self.options.initial_size,
            };
            return Some(even(first).min(max));
        };
        if last.accepted || last.size >= max {
            return None;
        }
        let size = last.size as f64;
        let predicted = self
            .power_law()
            .and_then(|law| law.size_for(self.options.threshold));
        let next = match self.options.schedule {
            // the size the law predicts from the last test, with the margin; a test which
            // did not confirm its size is followed by a larger one
            Schedule::Pilot => predicted.map_or(2.0 * size, |predicted| {
                (self.options.margin * predicted).max(1.05 * size)
            }),
            // the size the fitted law predicts, with a margin for the scatter of the
            // statistic, within a step which neither stalls nor overshoots
            Schedule::Doubling => predicted.map_or(size * self.options.growth, |predicted| {
                (1.1 * predicted).clamp(1.25 * size, 8.0 * size)
            }),
        };
        // a size beyond every sample is the largest one
        let next = if next.is_finite() {
            next.ceil().min(max as f64) as usize
        } else {
            max
        };
        Some(even(next).clamp(last.size + 2, max))
    }

    /// Tests `sample` for reproducibility, the result of its size.
    ///
    /// # Errors
    ///
    /// For a sample the test does not take.
    pub fn test(&mut self, sample: &Sample) -> Result<&SizeTest, Error> {
        let errors = reproducibility::sample_error(sample, &self.options.sampling)?;
        Ok(self.record(errors))
    }

    /// Takes the evaluations of the test for reproducibility of a sample, which were sampled
    /// elsewhere ([`reproducibility::Sampler`]): the result of its size.
    pub fn record(&mut self, errors: ErrorSample) -> &SizeTest {
        let statistic = errors.mean + self.options.deviations * errors.stdev;
        self.tests.push(SizeTest {
            size: errors.size,
            mean: errors.mean,
            stdev: errors.stdev,
            evaluations: errors.errors.len(),
            statistic,
            accepted: statistic < self.options.threshold,
        });
        self.last = Some(errors);
        self.tests.last().expect("the test")
    }

    /// The evaluations of the EFECT error of the last test.
    #[must_use]
    pub fn last_errors(&self) -> Option<&ErrorSample> {
        self.last.as_ref()
    }

    /// The report of `sample`, the sample of the last test: the ECFs of its first half with
    /// the statistics of the test.
    ///
    /// # Errors
    ///
    /// Without a test, or for a sample of another size than the one of the last test.
    pub fn report(&self, sample: &Sample) -> Result<EfectReport, Error> {
        let Some(test) = self.tests.last() else {
            return Err(Error::invalid("no size was tested"));
        };
        if test.size != sample.size() {
            return Err(Error::invalid(format!(
                "the sample has {} replicates, the last test {}",
                sample.size(),
                test.size
            )));
        }
        EfectReport::new(
            &sample.subsample(0..sample.size() / 2),
            &self.options.sampling.ecf,
            test.mean,
            test.stdev,
            self.options.sig_figs,
        )
    }
}

/// The outcome of the workflow of a modeler.
#[derive(Debug, Clone)]
pub struct ModelerOutcome {
    /// The sizes tested, in their order.
    pub tests: Vec<SizeTest>,
    /// Whether the last size was accepted.
    pub accepted: bool,
    /// The report of the last size: of the accepted sample, or of the largest one when no
    /// size was accepted (its statistics tell how far it is from reproducible).
    pub report: EfectReport,
    /// The evaluations of the EFECT error of the last size.
    pub errors: ErrorSample,
    /// The power law of the statistic over the sizes.
    pub power_law: Option<PowerLaw>,
}

/// Runs the workflow of a modeler with the replicates of `source`; `progress` is called
/// after the test of every size.
///
/// `sample` is the sample to grow, empty or with the first replicates of the source. It
/// holds the replicates of the last size afterwards, rounded to the significant figures.
///
/// # Errors
///
/// If the source fails or the options are not usable.
pub fn run(
    source: &mut dyn Source,
    sample: &mut Sample,
    options: &ModelerOptions,
    progress: &mut dyn FnMut(&SizeTest),
) -> Result<ModelerOutcome, Error> {
    let mut modeler = Modeler::new(*options)?;
    sample.round(options.sig_figs);
    while let Some(size) = modeler.next_size() {
        let from = sample.size();
        if size > from {
            source.extend(sample, size - from)?;
            if sample.size() != size {
                return Err(Error::Source(format!(
                    "{} replicates were asked for, {} were given",
                    size - from,
                    sample.size() - from
                )));
            }
            sample.round_from(from, options.sig_figs);
        }
        let test = modeler.test(sample)?;
        progress(test);
    }
    Ok(ModelerOutcome {
        accepted: modeler.accepted(),
        report: modeler.report(sample)?,
        errors: modeler.last_errors().cloned().expect("a tested size"),
        power_law: modeler.power_law(),
        tests: modeler.tests,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Stream;

    /// Replicates of a normal value and its square, the replicate `i` from the seed `i`.
    struct Normal {
        calls: usize,
    }

    impl Source for Normal {
        fn extend(&mut self, sample: &mut Sample, count: usize) -> Result<(), Error> {
            self.calls += 1;
            for i in sample.size()..sample.size() + count {
                let x = 5.0 + Stream::new(i as u64).normal();
                sample.push(&[x, x * x])?;
            }
            Ok(())
        }
    }

    fn sample() -> Sample {
        Sample::new(vec!["x".into()], vec![0.0, 1.0]).unwrap()
    }

    #[test]
    fn the_sample_grows_to_the_convergence_point() {
        let mut source = Normal { calls: 0 };
        let mut sample = sample();
        let mut seen = Vec::new();
        let options = ModelerOptions {
            schedule: Schedule::Doubling,
            ..ModelerOptions::default()
        };
        let outcome = run(&mut source, &mut sample, &options, &mut |test| {
            seen.push(test.size);
        })
        .unwrap();
        assert!(outcome.accepted);
        let last = outcome.tests.last().unwrap();
        assert!(last.statistic < 0.075);
        assert!(
            outcome.tests[..outcome.tests.len() - 1]
                .iter()
                .all(|t| !t.accepted)
        );
        assert_eq!(
            seen,
            outcome.tests.iter().map(|t| t.size).collect::<Vec<_>>()
        );
        assert!(seen.windows(2).all(|w| w[0] < w[1]) && seen[0] == 100);
        assert_eq!(sample.size(), last.size);
        assert_eq!(outcome.report.sample_size, last.size / 2);
        assert_eq!(outcome.report.error_metric_mean, last.mean);
        assert_eq!(outcome.report.sig_figs, 6);
        // the prediction of the power law saves sizes: a doubling alone takes more tests
        assert!(source.calls <= 8, "{}", source.calls);
        let law = outcome.power_law.unwrap();
        assert!(law.b < -0.3 && law.b > -0.7, "{law:?}");
    }

    #[test]
    fn a_pilot_predicts_the_size_and_one_test_confirms_it() {
        let mut source = Normal { calls: 0 };
        let mut sample = sample();
        let options = ModelerOptions::default();
        assert_eq!(options.schedule, Schedule::Pilot);
        let outcome = run(&mut source, &mut sample, &options, &mut |_| {}).unwrap();
        assert!(outcome.accepted);
        let (pilot, last) = (&outcome.tests[0], outcome.tests.last().unwrap());
        assert_eq!(pilot.size, 1000);
        assert!(!pilot.accepted && last.statistic < 0.075);
        // the predicted size: the pilot size by the square of the statistic over the
        // threshold, with the margin
        let predicted = options.margin * 1000.0 * (pilot.statistic / 0.075).powi(2);
        assert_eq!(outcome.tests[1].size, even(predicted.ceil() as usize));
        assert!(outcome.tests.len() <= 3 && source.calls == outcome.tests.len());
        let law = outcome.power_law.unwrap();
        assert_eq!(law.b, -0.5);
        assert_eq!(law.a, last.statistic * (last.size as f64).sqrt());
        // the statistic of the confirmed size is close to the one the law predicts
        let expected = pilot.statistic * (1000.0 / outcome.tests[1].size as f64).sqrt();
        assert!((outcome.tests[1].statistic / expected - 1.0).abs() < 0.15);
        // a pilot which is reproducible is accepted
        let options = ModelerOptions {
            threshold: 0.5,
            ..options
        };
        let outcome = run(
            &mut Normal { calls: 0 },
            &mut self::sample(),
            &options,
            &mut |_| {},
        )
        .unwrap();
        assert!(outcome.accepted && outcome.tests.len() == 1);
        assert!(
            Modeler::new(ModelerOptions {
                margin: 0.9,
                ..options
            })
            .is_err()
        );
    }

    #[test]
    fn the_largest_size_ends_the_workflow() {
        let mut source = Normal { calls: 0 };
        let mut sample = sample();
        let options = ModelerOptions {
            max_size: 300,
            schedule: Schedule::Doubling,
            ..ModelerOptions::default()
        };
        let outcome = run(&mut source, &mut sample, &options, &mut |_| {}).unwrap();
        assert!(!outcome.accepted);
        assert_eq!(outcome.tests.last().unwrap().size, 300);
        assert_eq!(outcome.report.sample_size, 150);
        assert!(
            Modeler::new(ModelerOptions {
                threshold: 0.0,
                ..options
            })
            .is_err()
        );
    }
}
