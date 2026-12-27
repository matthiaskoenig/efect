//! The test `ks`: the statistic of Kolmogorov and Smirnov of every cell.
//!
//! Two samples are compared through the empirical distribution functions (EDFs) of every
//! cell, a time and a variable: the statistic of a cell is the largest difference of its two
//! EDFs, and the statistic of a comparison the largest one over the cells.
//!
//! - A modeler simulates the number of replicates at which two independent samples differ
//!   by no more than a tolerance in every cell ([`KsOptions::size`]), and publishes the
//!   EDFs of the sample ([`KsReport`]).
//! - A curator simulates as many replicates and tests every cell against the report
//!   ([`compare`]): the exact p-values of the cells are adjusted by the procedure of Holm,
//!   and the report is reproduced when no cell is rejected.
//!
//! The cells are independent pieces of work: [`cells`] and [`distances`] run on a part of
//! the times, and [`KsReport::from_cells`] and [`decide`] take the pieces of all parts.

use crate::curator::select;
use crate::edf::{self, Edf, KsStatistic};
use crate::modeler::Source;
use crate::{Error, Sample};

/// The version of the reports of the test `ks`.
pub const KS_VERSION: u32 = 1;

/// A sample of `sample` grown by `source` to `size` replicates at least, with the new
/// replicates rounded to `sig_figs` significant figures.
pub(crate) fn grow(
    source: &mut dyn Source,
    sample: &mut Sample,
    size: usize,
    sig_figs: u32,
) -> Result<(), Error> {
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
        sample.round_from(from, sig_figs);
    }
    Ok(())
}

/// Runs the workflow of a modeler with the replicates of `source`: simulates the sample
/// size of the options and writes the report of the sample.
///
/// `sample` is the sample to grow, empty or with the first replicates of the source. It
/// holds the replicates of the report afterwards, rounded to the significant figures.
///
/// # Errors
///
/// If the source fails or the options are not usable.
pub fn run(
    source: &mut dyn Source,
    sample: &mut Sample,
    options: &KsOptions,
) -> Result<KsReport, Error> {
    let size = options.size(sample.n_cells())?;
    sample.round(options.sig_figs);
    grow(source, sample, size, options.sig_figs)?;
    if sample.size() > size {
        *sample = sample.subsample(0..size);
    }
    KsReport::new(sample, options)
}

/// The options of the test `ks`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct KsOptions {
    /// The tolerance: the largest difference of two distribution functions, a probability.
    pub tolerance: f64,
    /// The level: the probability with which two samples of the model may exceed the
    /// tolerance, and the significance level of the check on the halves.
    pub alpha: f64,
    /// The largest number of knots of a distribution function of the report; 0 stores
    /// every one exactly.
    pub knots: usize,
    /// The significant figures the results are rounded to.
    pub sig_figs: u32,
}

impl Default for KsOptions {
    fn default() -> Self {
        Self {
            tolerance: 0.05,
            alpha: 0.05,
            knots: 200,
            sig_figs: 6,
        }
    }
}

impl KsOptions {
    /// Checks the options.
    ///
    /// # Errors
    ///
    /// For a tolerance or a level outside of 0 to 1, or no significant figure.
    pub fn check(&self) -> Result<(), Error> {
        edf::check_tolerance(self.tolerance)?;
        edf::check_alpha(self.alpha)?;
        if self.sig_figs == 0 {
            return Err(Error::invalid("the significant figures are positive"));
        }
        Ok(())
    }

    /// The sample size of a model of `cells` cells ([`edf::sample_size`]).
    ///
    /// # Errors
    ///
    /// For options which are not usable.
    pub fn size(&self, cells: usize) -> Result<usize, Error> {
        self.check()?;
        edf::sample_size(cells, self.tolerance, self.alpha)
    }
}

/// A cell of the sample of a modeler: its EDF, and the statistic of its halves.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cell {
    /// The EDF of the values of the cell.
    pub edf: Edf,
    /// The statistic of Kolmogorov and Smirnov of the first half of the replicates and the
    /// second half.
    pub halves: f64,
}

/// The EDF of `values` with `knots` knots at most and the statistic of its halves: each
/// half is sorted, and the sorted halves are merged.
pub(crate) fn cell(values: &[f64], knots: usize) -> Cell {
    let half = values.len() / 2;
    let (first, second) = (edf::sorted(&values[..half]), edf::sorted(&values[half..]));
    Cell {
        halves: halves_statistic(&first, &second, &values[half..]),
        edf: Edf::new(&edf::merge(&first, &second), knots),
    }
}

/// The statistic of the halves of a sample: of the ascending first half `first` and the
/// second half, whose values are `rest` in their order and `second` ascending. Of an odd
/// number of values the last one is in no half, so the halves are of one size.
pub(crate) fn halves_statistic(first: &[f64], second: &[f64], rest: &[f64]) -> f64 {
    if first.is_empty() {
        0.0
    } else if second.len() == first.len() {
        edf::ks_statistic(first, second)
    } else {
        edf::ks_statistic(first, &edf::sorted(&rest[..first.len()]))
    }
}

/// The cells of `sample`, in the order of its times and within a time of its variables.
///
/// # Errors
///
/// For an empty sample.
pub fn cells(sample: &Sample, knots: usize) -> Result<Vec<Cell>, Error> {
    if sample.size() == 0 {
        return Err(Error::invalid(
            "an empty sample has no distribution function",
        ));
    }
    Ok(crate::map_cells(sample.cells(), |values| {
        cell(values, knots)
    }))
}

/// The check of a modeler on the halves of the sample: the first half of the replicates
/// against the second half.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Halves {
    /// The largest statistic of Kolmogorov and Smirnov of the halves.
    pub statistic: f64,
    /// The time of the largest statistic; of a projection of the test `joint` no time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<f64>,
    /// The variable of the largest statistic; of a projection of the test `joint` none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable: Option<String>,
    /// The direction of the largest statistic, of the test `joint`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<usize>,
    /// The smallest p-value of the hypotheses, adjusted by the procedure of Holm: below
    /// the level the halves differ more than halves of independent replicates do.
    pub p_value: f64,
    /// The energy distance of the halves, of the test `joint`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<f64>,
}

/// The largest of `statistics` with its index, and the smallest adjusted p-value of the
/// statistics as ones of two samples of the size `size`.
pub(crate) fn largest(statistics: &[f64], size: usize) -> (usize, f64, f64) {
    let (mut worst, mut statistic) = (0, 0.0);
    for (index, value) in statistics.iter().enumerate() {
        if *value > statistic {
            (worst, statistic) = (index, *value);
        }
    }
    let p = edf::ks_p_value(statistic, size, size);
    let adjusted = (statistics.len() as f64 * p).min(1.0);
    (worst, statistic, adjusted)
}

/// The report of the test `ks`: the EDFs of every cell of the sample of a modeler.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KsReport {
    /// The test of the report, `"ks"`.
    pub test: String,
    /// The version of the format of the report.
    pub version: u32,
    /// The names of the variables.
    pub variable_names: Vec<String>,
    /// The simulation times.
    pub simulation_times: Vec<f64>,
    /// The number of replicates the EDFs are of.
    pub sample_size: usize,
    /// The significant figures the results were rounded to.
    #[serde(rename = "numberOfSigFigs")]
    pub sig_figs: u32,
    /// The tolerance the sample size follows from.
    pub tolerance: f64,
    /// The level the sample size follows from.
    pub alpha: f64,
    /// The largest number of knots of an EDF, 0 for exact EDFs.
    pub knots: usize,
    /// The largest uncertainty of a compressed EDF between two knots, a probability.
    pub resolution: f64,
    /// The check on the halves of the sample.
    pub halves: Halves,
    /// The EDF of every cell, in the order of the times and within a time of the variables.
    pub distributions: Vec<Edf>,
}

impl KsReport {
    /// The report of `sample`.
    ///
    /// # Errors
    ///
    /// For an empty sample or options which are not usable.
    pub fn new(sample: &Sample, options: &KsOptions) -> Result<Self, Error> {
        Self::from_cells(
            sample.variables().to_vec(),
            sample.times().to_vec(),
            sample.size(),
            options,
            cells(sample, options.knots)?,
        )
    }

    /// The report of the cells ([`cells`]) of a sample of `size` replicates of the
    /// variables and the times: of all parts of the times, in their order.
    ///
    /// # Errors
    ///
    /// If the cells are not the ones of the variables and times, or the options are not
    /// usable.
    pub fn from_cells(
        variables: Vec<String>,
        times: Vec<f64>,
        size: usize,
        options: &KsOptions,
        cells: Vec<Cell>,
    ) -> Result<Self, Error> {
        options.check()?;
        if cells.len() != variables.len() * times.len() || cells.is_empty() {
            return Err(Error::invalid(format!(
                "{} cells are not the ones of {} times and {} variables",
                cells.len(),
                times.len(),
                variables.len()
            )));
        }
        let statistics: Vec<f64> = cells.iter().map(|cell| cell.halves).collect();
        let (worst, statistic, p_value) = largest(&statistics, size / 2);
        let report = Self {
            test: "ks".to_string(),
            version: KS_VERSION,
            halves: Halves {
                statistic,
                time: Some(times[worst / variables.len()]),
                variable: Some(variables[worst % variables.len()].clone()),
                direction: None,
                p_value,
                energy: None,
            },
            variable_names: variables,
            simulation_times: times,
            sample_size: size,
            sig_figs: options.sig_figs,
            tolerance: options.tolerance,
            alpha: options.alpha,
            knots: options.knots,
            resolution: cells
                .iter()
                .map(|cell| cell.edf.resolution())
                .fold(0.0, f64::max),
            distributions: cells.into_iter().map(|cell| cell.edf).collect(),
        };
        report.validate()?;
        Ok(report)
    }

    /// The EDF of the time `time` and the variable `variable`.
    #[must_use]
    pub fn distribution(&self, time: usize, variable: usize) -> &Edf {
        &self.distributions[time * self.variable_names.len() + variable]
    }

    /// The part of the report at the times of the indices `times`.
    ///
    /// # Panics
    ///
    /// If the range exceeds the times of the report.
    #[must_use]
    pub fn part(&self, times: std::ops::Range<usize>) -> Self {
        let n = self.variable_names.len();
        Self {
            simulation_times: self.simulation_times[times.clone()].to_vec(),
            distributions: self.distributions[times.start * n..times.end * n].to_vec(),
            ..self.clone()
        }
    }

    /// Checks that the report is complete and consistent.
    ///
    /// # Errors
    ///
    /// With the first inconsistency.
    pub fn validate(&self) -> Result<(), Error> {
        if self.test != "ks" {
            return Err(Error::report(format!(
                "the test of the report is {}, not ks",
                self.test
            )));
        }
        if self.version != KS_VERSION {
            return Err(Error::report(format!(
                "the version {} of the report is not the version {KS_VERSION} this tool reads",
                self.version
            )));
        }
        check_frame(
            &self.variable_names,
            &self.simulation_times,
            self.sample_size,
            self.sig_figs,
        )?;
        check_numbers(self.tolerance, self.alpha, self.resolution, &self.halves)?;
        if self.distributions.len() != self.variable_names.len() * self.simulation_times.len() {
            return Err(Error::report(format!(
                "{} distribution functions are not the ones of {} times and {} variables",
                self.distributions.len(),
                self.simulation_times.len(),
                self.variable_names.len()
            )));
        }
        check_size(
            self.sample_size,
            self.distributions.len(),
            self.tolerance,
            self.alpha,
        )?;
        check_distributions(&self.distributions, self.sample_size)
    }

    /// The JSON text of the report.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a report of finite numbers")
    }

    /// Reads the JSON value of a report.
    ///
    /// # Errors
    ///
    /// For a value which is no complete and consistent report.
    pub fn from_value(value: &serde_json::Value) -> Result<Self, Error> {
        let report: Self =
            serde_json::from_value(value.clone()).map_err(|e| Error::report(e.to_string()))?;
        report.validate()?;
        Ok(report)
    }

    /// Reads the JSON text of a report.
    ///
    /// # Errors
    ///
    /// For a text which is no complete and consistent report.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let report: Self = serde_json::from_str(text).map_err(|e| Error::report(e.to_string()))?;
        report.validate()?;
        Ok(report)
    }
}

/// Checks the variables, the times, the size and the figures of a report.
pub(crate) fn check_frame(
    variables: &[String],
    times: &[f64],
    size: usize,
    sig_figs: u32,
) -> Result<(), Error> {
    if variables.is_empty() || times.is_empty() {
        return Err(Error::report("the report has no variable or no time"));
    }
    for (i, name) in variables.iter().enumerate() {
        if variables[..i].contains(name) {
            return Err(Error::report(format!("the variable {name} is repeated")));
        }
    }
    if times.iter().any(|t| !t.is_finite()) {
        return Err(Error::report("a simulation time is not finite"));
    }
    if size < 2 {
        return Err(Error::report("the sample size is below 2"));
    }
    if sig_figs == 0 {
        return Err(Error::report("the significant figures are not positive"));
    }
    Ok(())
}

/// Checks the numbers of the header of a report.
pub(crate) fn check_numbers(
    tolerance: f64,
    alpha: f64,
    resolution: f64,
    halves: &Halves,
) -> Result<(), Error> {
    if !(tolerance > 0.0 && tolerance < 1.0) || !(alpha > 0.0 && alpha < 1.0) {
        return Err(Error::report(
            "the tolerance and the level are between 0 and 1",
        ));
    }
    if !(0.0..=1.0).contains(&resolution)
        || !(0.0..=1.0).contains(&halves.statistic)
        || !(0.0..=1.0).contains(&halves.p_value)
        || halves.energy.is_some_and(|e| !(e >= 0.0 && e.is_finite()))
    {
        return Err(Error::report(
            "the resolution and the statistics of the halves are no probabilities",
        ));
    }
    Ok(())
}

/// Checks that a report of `size` replicates supports its claim: two samples of this size
/// differ by at most the tolerance in each of the `hypotheses` distribution functions with
/// the probability `1 - alpha` at least ([`edf::sample_size`]).
pub(crate) fn check_size(
    size: usize,
    hypotheses: usize,
    tolerance: f64,
    alpha: f64,
) -> Result<(), Error> {
    let needed = edf::sample_size(hypotheses, tolerance, alpha)
        .map_err(|error| Error::report(error.to_string()))?;
    if size < needed {
        return Err(Error::report(format!(
            "the sample size {size} is below the {needed} replicates which the tolerance \
             {tolerance} at the level {alpha} needs for {hypotheses} distribution functions"
        )));
    }
    Ok(())
}

/// Checks that every EDF is consistent and of `size` values.
pub(crate) fn check_distributions(distributions: &[Edf], size: usize) -> Result<(), Error> {
    for distribution in distributions {
        distribution.validate()?;
        if distribution.size() != size as u64 {
            return Err(Error::report(format!(
                "a distribution function is of {} values, the sample size is {size}",
                distribution.size()
            )));
        }
    }
    Ok(())
}

/// The test of one hypothesis of a comparison: a cell, or a direction of the test `joint`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Test {
    /// The statistic of Kolmogorov and Smirnov the p-value is of: a lower bound of the
    /// statistic for a compressed EDF.
    pub statistic: f64,
    /// An upper bound of the statistic, equal to it for an exact EDF.
    pub upper: f64,
    /// The p-value of the statistic.
    pub p_value: f64,
    /// The p-value adjusted by the procedure of Holm over all hypotheses.
    pub adjusted: f64,
}

/// The tests of the hypotheses of `statistics`, of two samples of the size `size`.
pub(crate) fn tests(statistics: &[KsStatistic], size: usize) -> Vec<Test> {
    let p_values: Vec<f64> = statistics
        .iter()
        .map(|statistic| edf::ks_p_value(statistic.lower, size, size))
        .collect();
    let adjusted = edf::holm(&p_values);
    statistics
        .iter()
        .zip(p_values)
        .zip(adjusted)
        .map(|((statistic, p_value), adjusted)| Test {
            statistic: statistic.lower,
            upper: statistic.upper,
            p_value,
            adjusted,
        })
        .collect()
}

/// The index of the test of the smallest adjusted p-value, and among equal ones of the
/// largest statistic: the hypothesis which differs most.
pub(crate) fn worst(tests: &[Test]) -> usize {
    let mut worst = 0;
    for (index, test) in tests.iter().enumerate() {
        let best = &tests[worst];
        if test.adjusted < best.adjusted
            || (test.adjusted == best.adjusted && test.statistic > best.statistic)
        {
            worst = index;
        }
    }
    worst
}

/// The result of the test of a curator with the test `ks`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KsComparison {
    /// The largest statistic of Kolmogorov and Smirnov over the cells (of compressed EDFs
    /// its lower bound).
    pub statistic: f64,
    /// The largest upper bound of the statistic over the cells.
    pub upper: f64,
    /// The time of the cell which differs most: the smallest adjusted p-value.
    pub time: f64,
    /// The variable of the cell which differs most.
    pub variable: String,
    /// The smallest p-value of the cells, adjusted by the procedure of Holm.
    pub p_value: f64,
    /// The significance level.
    pub alpha: f64,
    /// Whether the report is reproduced: no cell is rejected, the p-value is not below
    /// the level.
    pub reproduced: bool,
    /// The number of cells which are rejected.
    pub rejected: usize,
    /// The tolerance of the report.
    pub tolerance: f64,
    /// Whether the largest difference is within the tolerance for certain: its upper
    /// bound is.
    pub within_tolerance: bool,
    /// Whether the largest difference exceeds the tolerance for certain: its lower bound
    /// does. Two samples of the model of the reported size do so with the probability of
    /// the level of the report at most. Between the two the compressed distribution
    /// functions of the report do not resolve the tolerance.
    pub exceeds_tolerance: bool,
    /// The sample size of the report, and of the curator's sample.
    pub sample_size: usize,
    /// The largest statistic of every variable, in the order of the report.
    pub variable_statistics: Vec<f64>,
    /// The test of every cell, in the order of the times and within a time of the
    /// variables.
    pub cells: Vec<Test>,
}

/// The sample of a curator as the test takes it: the variables and times of `report` in
/// its order, the first replicates up to the reported sample size, rounded to the
/// significant figures of the report.
///
/// # Errors
///
/// If the sample has other variables or times than the report or is too small.
pub fn prepare(report: &KsReport, sample: &Sample) -> Result<Sample, Error> {
    report.validate()?;
    select(
        &report.variable_names,
        &report.simulation_times,
        report.sample_size,
        report.sig_figs,
        "the reported sample size",
        sample,
    )
}

/// The statistic of every cell of `own`, a sample of [`prepare`], against the EDFs of
/// `report`. A part of a report with the part of the sample at its times gives the
/// statistics of its cells.
///
/// # Errors
///
/// For a sample which is not the one of [`prepare`].
pub fn distances(report: &KsReport, own: &Sample) -> Result<Vec<KsStatistic>, Error> {
    if own.size() != report.sample_size
        || own.variables() != report.variable_names
        || own.times() != report.simulation_times
    {
        return Err(Error::invalid(
            "the sample is not the prepared sample of the report",
        ));
    }
    let pairs: Vec<(&Edf, &Vec<f64>)> = report.distributions.iter().zip(own.cells()).collect();
    Ok(crate::map_cells(&pairs, |(distribution, values)| {
        distribution.ks(&edf::sorted(values))
    }))
}

/// The result of the test of a curator from the statistics of all cells ([`distances`]).
///
/// # Errors
///
/// For statistics which are not the ones of the cells of the report, or a level outside of
/// 0 to 1.
pub fn decide(
    report: &KsReport,
    statistics: &[KsStatistic],
    alpha: f64,
) -> Result<KsComparison, Error> {
    edf::check_alpha(alpha)?;
    let n = report.variable_names.len();
    if statistics.len() != n * report.simulation_times.len() {
        return Err(Error::invalid(
            "the statistics are not the ones of the cells of the report",
        ));
    }
    let cells = tests(statistics, report.sample_size);
    let worst = worst(&cells);
    let mut variable_statistics = vec![0.0f64; n];
    for (cell, test) in cells.iter().enumerate() {
        variable_statistics[cell % n] = variable_statistics[cell % n].max(test.statistic);
    }
    let upper = cells.iter().map(|test| test.upper).fold(0.0, f64::max);
    let p_value = cells[worst].adjusted;
    let statistic = cells.iter().map(|test| test.statistic).fold(0.0, f64::max);
    Ok(KsComparison {
        statistic,
        upper,
        time: report.simulation_times[worst / n],
        variable: report.variable_names[worst % n].clone(),
        p_value,
        alpha,
        reproduced: p_value >= alpha,
        rejected: cells.iter().filter(|test| test.adjusted < alpha).count(),
        tolerance: report.tolerance,
        within_tolerance: upper <= report.tolerance,
        exceeds_tolerance: statistic > report.tolerance,
        sample_size: report.sample_size,
        variable_statistics,
        cells,
    })
}

/// Tests whether `sample`, the curator's sample of the reported size at least, reproduces
/// `report`.
///
/// # Errors
///
/// If the sample has other variables or times than the report or is too small.
pub fn compare(report: &KsReport, sample: &Sample, alpha: f64) -> Result<KsComparison, Error> {
    edf::check_alpha(alpha)?;
    let own = prepare(report, sample)?;
    decide(report, &distances(report, &own)?, alpha)
}

/// The comparison of two samples by the test `ks`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KsSamples {
    /// The largest statistic of Kolmogorov and Smirnov over the cells.
    pub statistic: f64,
    /// The time of the cell which differs most.
    pub time: f64,
    /// The variable of the cell which differs most.
    pub variable: String,
    /// The smallest p-value of the cells, adjusted by the procedure of Holm.
    pub p_value: f64,
    /// How the p-values were computed: exact for samples of one size.
    pub p_value_method: edf::PValueMethod,
    /// The statistic of every cell.
    pub cells: Vec<f64>,
}

/// The statistics of Kolmogorov and Smirnov of two samples of the same variables and
/// times, with the p-value of the largest difference.
///
/// # Errors
///
/// If the samples differ in their variables or times, or one is empty.
pub fn samples(a: &Sample, b: &Sample) -> Result<KsSamples, Error> {
    if a.variables() != b.variables() || a.times() != b.times() {
        return Err(Error::invalid(
            "the samples differ in their variables or their times",
        ));
    }
    if a.size() == 0 || b.size() == 0 {
        return Err(Error::invalid(
            "an empty sample has no distribution function",
        ));
    }
    let pairs: Vec<(&Vec<f64>, &Vec<f64>)> = a.cells().iter().zip(b.cells()).collect();
    let cells = crate::map_cells(&pairs, |(a, b)| {
        edf::ks_statistic(&edf::sorted(a), &edf::sorted(b))
    });
    let p_values: Vec<f64> = cells
        .iter()
        .map(|d| edf::ks_p_value(*d, a.size(), b.size()))
        .collect();
    let adjusted = edf::holm(&p_values);
    let mut worst = 0;
    for index in 0..cells.len() {
        if adjusted[index] < adjusted[worst]
            || (adjusted[index] == adjusted[worst] && cells[index] > cells[worst])
        {
            worst = index;
        }
    }
    let n = a.variables().len();
    Ok(KsSamples {
        statistic: cells.iter().copied().fold(0.0, f64::max),
        time: a.times()[worst / n],
        variable: a.variables()[worst % n].clone(),
        p_value: adjusted[worst],
        p_value_method: edf::ks_p_method(a.size(), b.size()),
        cells,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Stream;

    /// A sample of a normal value, its square and a count, at two times.
    fn sample(n: usize, seed: u64, shift: f64) -> Sample {
        let mut sample = Sample::new(vec!["x".into(), "k".into()], vec![0.0, 1.0]).unwrap();
        let mut stream = Stream::new(seed);
        for _ in 0..n {
            let x = shift + stream.normal();
            let k = stream.below(6) as f64;
            sample.push(&[x, k, x * x, k + 1.0]).unwrap();
        }
        sample
    }

    fn options() -> KsOptions {
        // a tolerance which samples of 508 replicates of 4 cells support
        KsOptions {
            tolerance: 0.1,
            knots: 50,
            ..KsOptions::default()
        }
    }

    #[test]
    fn a_report_holds_the_distribution_functions_of_the_sample() {
        let sample = sample(1000, 1, 0.0);
        let report = KsReport::new(&sample, &options()).unwrap();
        assert_eq!(report.sample_size, 1000);
        assert_eq!(report.distributions.len(), 4);
        // the normal cells are compressed, the counts exact
        assert!(!report.distribution(0, 0).exact && report.distribution(0, 1).exact);
        assert_eq!(
            report.distribution(1, 1).values,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        );
        assert_eq!(report.resolution, 19.0 / 1000.0);
        // the halves: the statistic of the two halves of a cell, by its definition
        let x = sample.cell(0, 0);
        let d = edf::ks_statistic(&edf::sorted(&x[..500]), &edf::sorted(&x[500..]));
        assert!(report.halves.statistic >= d);
        assert!(report.halves.p_value > 0.01);
        let again = KsReport::from_json(&report.to_json()).unwrap();
        assert_eq!(again, report);
        assert!(report.to_json().contains("\"numberOfSigFigs\":6"));
    }

    #[test]
    fn the_same_distribution_reproduces_a_report() {
        let report = KsReport::new(&sample(2100, 1, 0.0), &KsOptions::default()).unwrap();
        let result = compare(&report, &sample(2500, 2, 0.0), 0.05).unwrap();
        assert!(result.reproduced && result.rejected == 0, "{result:?}");
        assert!(result.statistic <= result.upper);
        assert_eq!(result.cells.len(), 4);
        assert_eq!(result.sample_size, 2100);
    }

    #[test]
    fn another_distribution_does_not_reproduce_a_report() {
        let report = KsReport::new(&sample(2100, 1, 0.0), &KsOptions::default()).unwrap();
        let result = compare(&report, &sample(2100, 2, 0.2), 0.05).unwrap();
        assert!(!result.reproduced && result.p_value < 1e-3, "{result:?}");
        assert_eq!(result.variable, "x");
        assert!(result.rejected >= 1 && !result.within_tolerance && result.exceeds_tolerance);
        // the counts did not change: their cells are not rejected
        assert!(result.cells[1].adjusted >= 0.05 && result.cells[3].adjusted >= 0.05);
    }

    #[test]
    fn the_parts_of_a_sample_give_the_report_and_the_test_of_the_whole() {
        let (first, second) = (sample(1500, 3, 0.0), sample(1500, 4, 0.05));
        let options = options();
        let report = KsReport::new(&first, &options).unwrap();
        let mut pieces = cells(&first.part(0..1), options.knots).unwrap();
        pieces.extend(cells(&first.part(1..2), options.knots).unwrap());
        let merged = KsReport::from_cells(
            first.variables().to_vec(),
            first.times().to_vec(),
            first.size(),
            &options,
            pieces,
        )
        .unwrap();
        assert_eq!(merged, report);
        let whole = compare(&report, &second, 0.05).unwrap();
        let own = prepare(&report, &second).unwrap();
        let mut statistics = distances(&report.part(0..1), &own.part(0..1)).unwrap();
        statistics.extend(distances(&report.part(1..2), &own.part(1..2)).unwrap());
        assert_eq!(decide(&report, &statistics, 0.05).unwrap(), whole);
    }

    #[test]
    fn a_report_which_is_not_consistent_is_refused() {
        let report = KsReport::new(&sample(600, 1, 0.0), &options()).unwrap();
        // a sample which is too small for the tolerance of its report claims too much
        let small = KsReport::new(&sample(500, 1, 0.0), &options()).unwrap_err();
        assert!(
            small.to_string().contains("below the 508 replicates"),
            "{small}"
        );
        let mut other = report.clone();
        other.tolerance = 0.05;
        assert!(other.validate().is_err());
        let mut other = report.clone();
        other.test = "joint".into();
        assert!(other.validate().is_err());
        let mut other = report.clone();
        other.distributions[0].counts[0] += 1;
        assert!(other.validate().is_err());
        let mut other = report.clone();
        other.distributions.pop();
        assert!(other.validate().is_err());
        assert!(KsReport::from_json("{}").is_err());
        assert!(compare(&report, &sample(400, 2, 0.0), 0.05).is_err());
        assert!(
            KsOptions {
                tolerance: 0.0,
                ..options()
            }
            .size(4)
            .is_err()
        );
        assert_eq!(KsOptions::default().size(51).unwrap(), 3050);
    }

    #[test]
    fn two_samples_are_compared_cell_by_cell() {
        let result = samples(&sample(1000, 1, 0.0), &sample(1000, 2, 0.3)).unwrap();
        assert_eq!(result.variable, "x");
        assert!(result.p_value < 1e-6 && result.cells.len() == 4);
        assert_eq!(result.p_value_method, edf::PValueMethod::Exact);
        let result = samples(&sample(1000, 1, 0.0), &sample(800, 2, 0.0)).unwrap();
        assert!(result.p_value > 0.05);
        assert_eq!(result.p_value_method, edf::PValueMethod::Asymptotic);
    }
}
