//! The test `joint`: the distribution of whole replicates, through random projections.
//!
//! A replicate is a point of the space of all cells. Two distributions on that space are
//! equal if and only if the distributions of all their projections on a direction are
//! (Cramer and Wold 1936), so the test projects every replicate on directions drawn from a
//! seed and compares, per direction, the empirical distribution functions (EDFs) of the
//! projections of two samples: by the statistic of Kolmogorov and Smirnov, which gives the
//! decision, and by the energy distance of Szekely and Rizzo, whose mean over the
//! directions estimates the energy distance of the replicates.
//!
//! The cells are standardized with constants of *calibration* replicates, which are in
//! neither sample, so the projection is a function fixed before the samples are drawn. A
//! cell without variance in the calibration cannot be standardized: it is left out of the
//! projection and tested by itself as in the test `ks`.
//!
//! The projection of a replicate is a sum over the times of sums which are rounded to a
//! grid on which a double adds exactly ([`Projector::project`]): the projections of the
//! parts of the times add up to the projection of the whole, bit for bit, in any order.

use crate::curator::select;
use crate::ecf;
use crate::edf::{self, Edf, KsStatistic};
use crate::ks::{self, Cell, Halves, KsOptions, Test};
use crate::modeler::Source;
use crate::rng::Stream;
use crate::{Error, Sample};

/// The version of the reports of the test `joint`.
pub const JOINT_VERSION: u32 = 1;

/// The options of the test `joint`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct JointOptions {
    /// The tolerance: the largest difference of the distribution functions of a
    /// projection, a probability.
    pub tolerance: f64,
    /// The level of the sample size and of the check on the halves.
    pub alpha: f64,
    /// The largest number of knots of a distribution function of the report; 0 stores
    /// every one exactly.
    pub knots: usize,
    /// The significant figures the results are rounded to.
    pub sig_figs: u32,
    /// The number of directions.
    pub directions: usize,
    /// The number of calibration replicates, which give the constants of the
    /// standardization and are in no sample.
    pub calibration: usize,
    /// The seed of the directions.
    pub seed: u64,
}

impl Default for JointOptions {
    fn default() -> Self {
        let ks = KsOptions::default();
        Self {
            tolerance: ks.tolerance,
            alpha: ks.alpha,
            knots: ks.knots,
            sig_figs: ks.sig_figs,
            directions: 64,
            calibration: 1000,
            seed: 0,
        }
    }
}

impl JointOptions {
    /// The options of the distribution functions.
    #[must_use]
    pub fn ks(&self) -> KsOptions {
        KsOptions {
            tolerance: self.tolerance,
            alpha: self.alpha,
            knots: self.knots,
            sig_figs: self.sig_figs,
        }
    }

    /// Checks the options.
    ///
    /// # Errors
    ///
    /// For options which are not usable.
    pub fn check(&self) -> Result<(), Error> {
        self.ks().check()?;
        if self.directions == 0 {
            return Err(Error::invalid("the test needs a direction"));
        }
        if self.calibration < 2 {
            return Err(Error::invalid(
                "the calibration needs two replicates at least",
            ));
        }
        Ok(())
    }

    /// The sample size for a projection `projector`: the one of its hypotheses, the
    /// directions and the cells without variance ([`edf::sample_size`]).
    ///
    /// # Errors
    ///
    /// For options which are not usable.
    pub fn size(&self, projector: &Projector) -> Result<usize, Error> {
        self.check()?;
        edf::sample_size(projector.hypotheses(), self.tolerance, self.alpha)
    }
}

/// The mean and the standard deviation (of the population) of every cell of `sample`, the
/// constants of a standardization. The constants of the parts of the times of a sample are
/// the ones of the sample, part after part.
///
/// # Errors
///
/// For an empty sample.
pub fn calibrate(sample: &Sample) -> Result<(Vec<f64>, Vec<f64>), Error> {
    if sample.size() == 0 {
        return Err(Error::invalid("an empty sample has no mean"));
    }
    Ok(
        crate::map_cells(sample.cells(), |values| ecf::mean_stdev(values))
            .into_iter()
            .unzip(),
    )
}

/// The sums of a time are multiples of `1 / GRID`.
const GRID: f64 = 4_294_967_296.0;
/// The sum of the moduli of the rounded sums of all times stays below this, so they add
/// exactly: `2^18 * GRID` is far below `2^53`.
const RANGE: f64 = 262_144.0;
/// `1.5 * 2^52`: adding and subtracting it rounds a double below `2^51` to a whole number,
/// to the nearest and ties to even, with two additions on every platform.
const ROUND: f64 = 6_755_399_441_055_744.0;

/// `sum` limited to `limit` and rounded to the grid.
#[inline]
fn grid(sum: f64, limit: f64) -> f64 {
    let sum = if sum.is_nan() {
        0.0
    } else {
        sum.clamp(-limit, limit)
    };
    ((sum * GRID + ROUND) - ROUND) / GRID
}

/// A standard normal double of the method of Box and Muller, with the functions of `libm`:
/// the same bits on every platform.
fn normal(stream: &mut Stream) -> f64 {
    let u = 1.0 - stream.uniform();
    let v = stream.uniform();
    libm::sqrt(-2.0 * libm::log(u)) * libm::cos(std::f64::consts::TAU * v)
}

/// The projection of replicates on directions: the directions of a seed and the constants
/// of the standardization of every cell.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Projector {
    /// The number of directions.
    pub directions: usize,
    /// The seed of the directions.
    pub seed: u64,
    /// The number of variables: the cells of a time.
    pub variables: usize,
    /// The mean of every cell, in the order of the times and within a time of the
    /// variables.
    pub means: Vec<f64>,
    /// The standard deviation of every cell; a cell of the standard deviation 0 is not
    /// projected.
    pub stdevs: Vec<f64>,
}

impl Projector {
    /// The projection of the constants `means` and `stdevs` of the cells of `variables`
    /// variables.
    ///
    /// # Errors
    ///
    /// For constants which are not the ones of whole times, or not finite.
    pub fn new(
        directions: usize,
        seed: u64,
        variables: usize,
        means: Vec<f64>,
        stdevs: Vec<f64>,
    ) -> Result<Self, Error> {
        let projector = Self {
            directions,
            seed,
            variables,
            means,
            stdevs,
        };
        projector.check()?;
        Ok(projector)
    }

    fn check(&self) -> Result<(), Error> {
        if self.variables == 0
            || self.means.is_empty()
            || self.means.len() != self.stdevs.len()
            || !self.means.len().is_multiple_of(self.variables)
        {
            return Err(Error::invalid(
                "the constants of a projection are a mean and a standard deviation per cell",
            ));
        }
        if self.means.iter().any(|m| !m.is_finite())
            || self.stdevs.iter().any(|s| !(s.is_finite() && *s >= 0.0))
        {
            return Err(Error::invalid(
                "the means of a projection are finite and its standard deviations not negative",
            ));
        }
        Ok(())
    }

    /// The number of times.
    #[must_use]
    pub fn times(&self) -> usize {
        self.means.len() / self.variables
    }

    /// The dimension of the projection: the number of cells with a variance.
    #[must_use]
    pub fn dimension(&self) -> usize {
        self.stdevs.iter().filter(|s| **s > 0.0).count()
    }

    /// The cells without variance, which are not projected: their indices, ascending.
    #[must_use]
    pub fn constants(&self) -> Vec<usize> {
        (0..self.stdevs.len())
            .filter(|cell| self.stdevs[*cell] == 0.0)
            .collect()
    }

    /// The number of directions which are tested: none without a cell to project.
    #[must_use]
    pub fn tested_directions(&self) -> usize {
        if self.dimension() == 0 {
            0
        } else {
            self.directions
        }
    }

    /// The number of hypotheses of a test: the directions and the cells without variance.
    #[must_use]
    pub fn hypotheses(&self) -> usize {
        self.tested_directions() + self.stdevs.len() - self.dimension()
    }

    /// The direction `index`: a vector of the dimension of the projection, uniform on the
    /// unit sphere. It is drawn from a stream of the seed and the index, as standard normal
    /// numbers divided by their norm.
    #[must_use]
    pub fn direction(&self, index: usize) -> Vec<f64> {
        let seed = Stream::new(self.seed ^ 0x6a6f_696e_7464_6972).next_u64()
            ^ (index as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut stream = Stream::new(seed);
        loop {
            let mut direction: Vec<f64> =
                (0..self.dimension()).map(|_| normal(&mut stream)).collect();
            let norm = libm::sqrt(direction.iter().map(|g| g * g).sum::<f64>());
            // a norm of 0 has the probability 0: draw again
            if norm > 0.0 {
                for g in &mut direction {
                    *g /= norm;
                }
                return direction;
            }
        }
    }

    /// The factor `gamma_d` which makes the mean over the directions of the energy
    /// distances of the projections the energy distance in `d` dimensions:
    /// `sqrt(pi) Gamma((d + 1) / 2) / Gamma(d / 2)`, the inverse of the mean modulus of a
    /// coordinate of a uniform direction. It is 1 for `d = 1`, `pi / 2` for `d = 2`, and
    /// `gamma_(d + 2) = gamma_d (d + 1) / d`.
    #[must_use]
    pub fn gamma(dimension: usize) -> f64 {
        if dimension == 0 {
            return 0.0;
        }
        let mut gamma = if dimension % 2 == 1 {
            1.0
        } else {
            std::f64::consts::FRAC_PI_2
        };
        let mut d = 2 - dimension % 2;
        while d < dimension {
            gamma *= (d + 1) as f64 / d as f64;
            d += 2;
        }
        gamma
    }

    /// The projections of the replicates of `sample`, which holds the times of the
    /// projection from `first_time` on (all of them, or a part): for every direction the
    /// values of the replicates, direction after direction.
    ///
    /// The projection of a replicate on a direction `u` is the sum over the times of
    /// `R(sum over the variables of (x - mean) * (u / stdev))`, where `R` limits a sum to
    /// `2^18 / times` and rounds it to a multiple of `2^-32`. The rounded sums add
    /// exactly, so the projections of the parts of the times of a sample add up
    /// ([`add`]) to the projections of the sample in any order.
    ///
    /// # Errors
    ///
    /// For a sample whose variables or times are not ones of the projection.
    pub fn project(&self, sample: &Sample, first_time: usize) -> Result<Vec<f64>, Error> {
        self.check()?;
        let variables = self.variables;
        if sample.variables().len() != variables || first_time + sample.times().len() > self.times()
        {
            return Err(Error::invalid(
                "the sample is not at variables and times of the projection",
            ));
        }
        let size = sample.size();
        let limit = RANGE / self.times() as f64;
        // the coordinate of the first cell of the sample in a direction
        let first = self.stdevs[..first_time * variables]
            .iter()
            .filter(|s| **s > 0.0)
            .count();
        let directions: Vec<usize> = (0..self.tested_directions()).collect();
        let rows = crate::map_cells(&directions, |index| {
            let direction = self.direction(*index);
            let mut projection = vec![0.0f64; size];
            let mut sum = vec![0.0f64; size];
            let mut coordinate = first;
            for time in 0..sample.times().len() {
                sum.fill(0.0);
                let mut any = false;
                for variable in 0..variables {
                    let cell = (first_time + time) * variables + variable;
                    let stdev = self.stdevs[cell];
                    if stdev > 0.0 {
                        let weight = direction[coordinate] / stdev;
                        let mean = self.means[cell];
                        coordinate += 1;
                        any = true;
                        for (sum, value) in sum.iter_mut().zip(sample.cell(time, variable)) {
                            *sum += (value - mean) * weight;
                        }
                    }
                }
                if any {
                    for (projection, sum) in projection.iter_mut().zip(&sum) {
                        *projection += grid(*sum, limit);
                    }
                }
            }
            projection
        });
        Ok(rows.concat())
    }
}

/// Adds the projections `part` of a part of the times to `total`.
///
/// # Errors
///
/// For projections of another size.
pub fn add(total: &mut [f64], part: &[f64]) -> Result<(), Error> {
    if total.len() != part.len() {
        return Err(Error::invalid("the projections are not of one size"));
    }
    for (total, part) in total.iter_mut().zip(part) {
        *total += part;
    }
    Ok(())
}

/// The cells without variance of the part of a sample at the times from `first_time` on,
/// in their order: their EDFs with the statistics of their halves.
///
/// # Errors
///
/// For a sample which is not at times of the projection.
pub fn constant_cells(
    projector: &Projector,
    sample: &Sample,
    first_time: usize,
    knots: usize,
) -> Result<Vec<Cell>, Error> {
    let cells = constants_of(projector, sample, first_time)?;
    Ok(crate::map_cells(&cells, |cell| {
        ks::cell(&sample.cells()[*cell], knots)
    }))
}

/// The cells of `sample`, which is at the times from `first_time` on, which the projection
/// leaves out.
fn constants_of(
    projector: &Projector,
    sample: &Sample,
    first_time: usize,
) -> Result<Vec<usize>, Error> {
    let first = first_time * projector.variables;
    if sample.variables().len() != projector.variables
        || sample.size() == 0
        || first + sample.n_cells() > projector.stdevs.len()
    {
        return Err(Error::invalid(
            "the sample is not at variables and times of the projection",
        ));
    }
    Ok((0..sample.n_cells())
        .filter(|cell| projector.stdevs[first + cell] == 0.0)
        .collect())
}

/// The report of the test `joint`: the EDFs of the projections of the sample of a modeler,
/// with what a curator needs to project in the same way.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JointReport {
    /// The test of the report, `"joint"`.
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
    /// The number of calibration replicates the constants are of.
    pub calibration_size: usize,
    /// The number of directions.
    pub directions: usize,
    /// The seed of the directions.
    pub seed: u64,
    /// The mean of every cell in the calibration.
    pub means: Vec<f64>,
    /// The standard deviation of every cell in the calibration, 0 for a cell which is not
    /// projected.
    pub stdevs: Vec<f64>,
    /// The EDF of the projections on every direction.
    pub projections: Vec<Edf>,
    /// The EDFs of the cells which are not projected, in the order of the cells.
    pub constants: Vec<Edf>,
}

/// The ascending projections of every direction of `projections`, the values of `size`
/// replicates direction after direction.
fn sorted_rows(projections: &[f64], size: usize) -> Vec<Vec<f64>> {
    let rows: Vec<&[f64]> = projections.chunks_exact(size).collect();
    crate::map_cells(&rows, |row| edf::sorted(row))
}

impl JointReport {
    /// The report of `sample` with the constants of `calibration`, a sample of other
    /// replicates.
    ///
    /// # Errors
    ///
    /// For samples which do not fit or options which are not usable.
    pub fn new(
        calibration: &Sample,
        sample: &Sample,
        options: &JointOptions,
    ) -> Result<Self, Error> {
        if calibration.variables() != sample.variables() || calibration.times() != sample.times() {
            return Err(Error::invalid(
                "the calibration and the sample differ in their variables or their times",
            ));
        }
        let (means, stdevs) = calibrate(calibration)?;
        let projector = Projector::new(
            options.directions,
            options.seed,
            sample.variables().len(),
            means,
            stdevs,
        )?;
        Self::from_parts(
            sample.variables().to_vec(),
            sample.times().to_vec(),
            calibration.size(),
            options,
            &projector,
            &projector.project(sample, 0)?,
            constant_cells(&projector, sample, 0, options.knots)?,
        )
    }

    /// The report from its pieces: the projections of the sample ([`Projector::project`],
    /// the parts of the times added up) and its cells without variance
    /// ([`constant_cells`], of all parts in their order).
    ///
    /// # Errors
    ///
    /// For pieces which do not fit or options which are not usable.
    pub fn from_parts(
        variables: Vec<String>,
        times: Vec<f64>,
        calibration_size: usize,
        options: &JointOptions,
        projector: &Projector,
        projections: &[f64],
        constants: Vec<Cell>,
    ) -> Result<Self, Error> {
        options.check()?;
        projector.check()?;
        let directions = projector.tested_directions();
        let size = match constants.first() {
            Some(cell) => cell.edf.size() as usize,
            None => projections.len() / directions.max(1),
        };
        if projector.variables != variables.len()
            || projector.times() != times.len()
            || projector.directions != options.directions
            || projector.seed != options.seed
            || projections.len() != directions * size
            || constants.len() != projector.stdevs.len() - projector.dimension()
            || size < 2
        {
            return Err(Error::invalid(
                "the projections and the cells are not the ones of the sample",
            ));
        }
        let half = size / 2;
        let rows: Vec<&[f64]> = projections.chunks_exact(size).collect();
        // per direction: the EDF, and the statistic and the energy distance of the halves
        let pieces = crate::map_cells(&rows, |row| {
            let (first, second) = (edf::sorted(&row[..half]), edf::sorted(&row[half..]));
            // of an odd number of replicates the last one is in no half
            let even = if second.len() == half {
                second.clone()
            } else {
                edf::sorted(&row[half..2 * half])
            };
            (
                Edf::new(&edf::merge(&first, &second), options.knots),
                edf::ks_statistic(&first, &even),
                edf::energy_distance(&first, &even),
            )
        });
        let mut statistics: Vec<f64> = pieces.iter().map(|piece| piece.1).collect();
        statistics.extend(constants.iter().map(|cell| cell.halves));
        let (worst, statistic, p_value) = ks::largest(&statistics, half);
        let energy = if directions == 0 {
            0.0
        } else {
            Projector::gamma(projector.dimension())
                * pieces.iter().map(|piece| piece.2).sum::<f64>()
                / directions as f64
        };
        let constant = (worst >= directions).then(|| projector.constants()[worst - directions]);
        let projections: Vec<Edf> = pieces.into_iter().map(|piece| piece.0).collect();
        let constants: Vec<Edf> = constants.into_iter().map(|cell| cell.edf).collect();
        let report = Self {
            test: "joint".to_string(),
            version: JOINT_VERSION,
            halves: Halves {
                statistic,
                time: constant.map(|cell| times[cell / variables.len()]),
                variable: constant.map(|cell| variables[cell % variables.len()].clone()),
                direction: (worst < directions).then_some(worst),
                p_value,
                energy: Some(energy),
            },
            variable_names: variables,
            simulation_times: times,
            sample_size: size,
            sig_figs: options.sig_figs,
            tolerance: options.tolerance,
            alpha: options.alpha,
            knots: options.knots,
            resolution: projections
                .iter()
                .chain(&constants)
                .map(Edf::resolution)
                .fold(0.0, f64::max),
            calibration_size,
            directions: projector.directions,
            seed: projector.seed,
            means: projector.means.clone(),
            stdevs: projector.stdevs.clone(),
            projections,
            constants,
        };
        report.validate()?;
        Ok(report)
    }

    /// The projection of the report.
    #[must_use]
    pub fn projector(&self) -> Projector {
        Projector {
            directions: self.directions,
            seed: self.seed,
            variables: self.variable_names.len(),
            means: self.means.clone(),
            stdevs: self.stdevs.clone(),
        }
    }

    /// Checks that the report is complete and consistent.
    ///
    /// # Errors
    ///
    /// With the first inconsistency.
    pub fn validate(&self) -> Result<(), Error> {
        if self.test != "joint" {
            return Err(Error::report(format!(
                "the test of the report is {}, not joint",
                self.test
            )));
        }
        if self.version != JOINT_VERSION {
            return Err(Error::report(format!(
                "the version {} of the report is not the version {JOINT_VERSION} this tool reads",
                self.version
            )));
        }
        ks::check_frame(
            &self.variable_names,
            &self.simulation_times,
            self.sample_size,
            self.sig_figs,
        )?;
        ks::check_numbers(self.tolerance, self.alpha, self.resolution, &self.halves)?;
        if self.directions == 0 || self.calibration_size < 2 {
            return Err(Error::report(
                "the report has no direction or no calibration",
            ));
        }
        let cells = self.variable_names.len() * self.simulation_times.len();
        if self.means.len() != cells || self.stdevs.len() != cells {
            return Err(Error::report(format!(
                "the means and the standard deviations are not the ones of {cells} cells"
            )));
        }
        let projector = self.projector();
        projector
            .check()
            .map_err(|error| Error::report(error.to_string()))?;
        if self.projections.len() != projector.tested_directions()
            || self.constants.len() != cells - projector.dimension()
        {
            return Err(Error::report(
                "the distribution functions are not the ones of the directions and of the \
                 cells without variance",
            ));
        }
        ks::check_size(
            self.sample_size,
            projector.hypotheses(),
            self.tolerance,
            self.alpha,
        )?;
        ks::check_distributions(&self.projections, self.sample_size)?;
        ks::check_distributions(&self.constants, self.sample_size)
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

/// Runs the workflow of a modeler with the replicates of `source`: the calibration
/// replicates, then the sample of the size which follows from the options, and its report.
///
/// `sample` is the sample to grow, empty or with the first replicates of the source. It
/// holds the calibration replicates followed by the replicates of the report afterwards,
/// rounded to the significant figures.
///
/// # Errors
///
/// If the source fails or the options are not usable.
pub fn run(
    source: &mut dyn Source,
    sample: &mut Sample,
    options: &JointOptions,
) -> Result<JointReport, Error> {
    options.check()?;
    sample.round(options.sig_figs);
    ks::grow(source, sample, options.calibration, options.sig_figs)?;
    let calibration = sample.subsample(0..options.calibration);
    let (means, stdevs) = calibrate(&calibration)?;
    let projector = Projector::new(
        options.directions,
        options.seed,
        sample.variables().len(),
        means,
        stdevs,
    )?;
    let size = options.calibration + options.size(&projector)?;
    ks::grow(source, sample, size, options.sig_figs)?;
    if sample.size() > size {
        *sample = sample.subsample(0..size);
    }
    JointReport::new(
        &calibration,
        &sample.subsample(options.calibration..size),
        options,
    )
}

/// The hypothesis of a comparison which differs most: a direction, or a cell without
/// variance.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Worst {
    /// The index of the direction.
    pub direction: Option<usize>,
    /// The time of the cell.
    pub time: Option<f64>,
    /// The variable of the cell.
    pub variable: Option<String>,
}

/// The result of the test of a curator with the test `joint`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JointComparison {
    /// The largest statistic of Kolmogorov and Smirnov over the hypotheses (of compressed
    /// EDFs its lower bound).
    pub statistic: f64,
    /// The largest upper bound of the statistic.
    pub upper: f64,
    /// The estimate of the energy distance of the standardized replicates: the mean of the
    /// energy distances of the projections times the factor of the dimension.
    pub energy: f64,
    /// The lower end of the interval which holds the estimate of exact EDFs.
    pub energy_low: f64,
    /// The upper end of that interval.
    pub energy_high: f64,
    /// The hypothesis which differs most: the smallest adjusted p-value.
    pub worst: Worst,
    /// The smallest p-value of the hypotheses, adjusted by the procedure of Holm.
    pub p_value: f64,
    /// The significance level.
    pub alpha: f64,
    /// Whether the report is reproduced: no hypothesis is rejected.
    pub reproduced: bool,
    /// The number of hypotheses which are rejected.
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
    /// The dimension of the projection.
    pub dimension: usize,
    /// The test of every direction.
    pub directions: Vec<Test>,
    /// The energy distance of the projections of every direction.
    pub energies: Vec<f64>,
    /// The test of every cell without variance, in the order of the cells.
    pub constants: Vec<Test>,
    /// The EDF of the curator's projections on the direction which differs most among the
    /// directions, with the knots of the report.
    pub own: Option<Edf>,
}

/// The sample of a curator as the test takes it: the variables and times of `report` in
/// its order, the first replicates up to the reported sample size, rounded to the
/// significant figures of the report.
///
/// # Errors
///
/// If the sample has other variables or times than the report or is too small.
pub fn prepare(report: &JointReport, sample: &Sample) -> Result<Sample, Error> {
    prepare_part(report, sample, 0..report.simulation_times.len())
}

/// The part of the sample of [`prepare`] at the times of the indices `times` of the
/// report, of a sample which holds these times.
///
/// # Errors
///
/// If the report has no such times, or the sample has other variables or times or is too
/// small.
pub fn prepare_part(
    report: &JointReport,
    sample: &Sample,
    times: std::ops::Range<usize>,
) -> Result<Sample, Error> {
    report.validate()?;
    let times = report
        .simulation_times
        .get(times.clone())
        .filter(|times| !times.is_empty())
        .ok_or_else(|| {
            Error::invalid(format!(
                "the report has no times from {} to {}",
                times.start, times.end
            ))
        })?;
    select(
        &report.variable_names,
        times,
        report.sample_size,
        report.sig_figs,
        "the reported sample size",
        sample,
    )
}

/// The statistics of the cells without variance of `own`, the part of a sample of
/// [`prepare`] at the times from `first_time` on, against their EDFs of the report.
///
/// # Errors
///
/// For a sample which is not at times of the report.
pub fn constant_distances(
    report: &JointReport,
    own: &Sample,
    first_time: usize,
) -> Result<Vec<KsStatistic>, Error> {
    let projector = report.projector();
    let cells = constants_of(&projector, own, first_time)?;
    if own.size() != report.sample_size {
        return Err(Error::invalid(
            "the sample is not the prepared sample of the report",
        ));
    }
    // the index of the first of these cells among all cells without variance
    let first = projector.stdevs[..first_time * projector.variables]
        .iter()
        .filter(|s| **s == 0.0)
        .count();
    let pairs: Vec<(usize, usize)> = cells.into_iter().enumerate().collect();
    Ok(crate::map_cells(&pairs, |(index, cell)| {
        report.constants[first + index].ks(&edf::sorted(&own.cells()[*cell]))
    }))
}

/// The result of the test of a curator from its pieces: the projections of the curator's
/// sample ([`Projector::project`] with the projection of the report) and the statistics of
/// its cells without variance ([`constant_distances`]).
///
/// # Errors
///
/// For pieces which do not fit the report, or a level outside of 0 to 1.
pub fn decide(
    report: &JointReport,
    projections: &[f64],
    constants: &[KsStatistic],
    alpha: f64,
) -> Result<JointComparison, Error> {
    edf::check_alpha(alpha)?;
    let size = report.sample_size;
    let count = report.projections.len();
    if projections.len() != count * size || constants.len() != report.constants.len() {
        return Err(Error::invalid(
            "the projections and the statistics are not the ones of the report",
        ));
    }
    let sorted = sorted_rows(projections, size);
    let pairs: Vec<(&Edf, &Vec<f64>)> = report.projections.iter().zip(&sorted).collect();
    let pieces = crate::map_cells(&pairs, |(reported, own)| {
        (reported.ks(own), reported.energy(own))
    });
    let mut statistics: Vec<KsStatistic> = pieces.iter().map(|piece| piece.0).collect();
    statistics.extend_from_slice(constants);
    let tests = ks::tests(&statistics, size);
    let worst = ks::worst(&tests);
    let dimension = report.projector().dimension();
    let gamma = Projector::gamma(dimension);
    let mean = |values: &mut dyn Iterator<Item = f64>| {
        if count == 0 {
            0.0
        } else {
            gamma * values.sum::<f64>() / count as f64
        }
    };
    let energy = mean(&mut pieces.iter().map(|piece| piece.1.value));
    let bound = mean(&mut pieces.iter().map(|piece| piece.1.bound_squared)).sqrt();
    let root = energy.sqrt();
    let upper = tests.iter().map(|test| test.upper).fold(0.0, f64::max);
    let p_value = tests[worst].adjusted;
    let n = report.variable_names.len();
    let constant = (worst >= count).then(|| report.projector().constants()[worst - count]);
    // the EDF of the direction which differs most, for a plot
    let own = (count > 0).then(|| {
        let direction = ks::worst(&tests[..count]);
        Edf::new(&sorted[direction], report.knots)
    });
    let statistic = tests.iter().map(|test| test.statistic).fold(0.0, f64::max);
    Ok(JointComparison {
        statistic,
        upper,
        energy,
        energy_low: (root - bound).max(0.0).powi(2),
        energy_high: (root + bound).powi(2),
        worst: Worst {
            direction: (worst < count).then_some(worst),
            time: constant.map(|cell| report.simulation_times[cell / n]),
            variable: constant.map(|cell| report.variable_names[cell % n].clone()),
        },
        p_value,
        alpha,
        reproduced: p_value >= alpha,
        rejected: tests.iter().filter(|test| test.adjusted < alpha).count(),
        tolerance: report.tolerance,
        within_tolerance: upper <= report.tolerance,
        exceeds_tolerance: statistic > report.tolerance,
        sample_size: size,
        dimension,
        energies: pieces.iter().map(|piece| piece.1.value).collect(),
        constants: tests[count..].to_vec(),
        directions: tests[..count].to_vec(),
        own,
    })
}

/// Tests whether `sample`, the curator's sample of the reported size at least, reproduces
/// `report`.
///
/// # Errors
///
/// If the sample has other variables or times than the report or is too small.
pub fn compare(
    report: &JointReport,
    sample: &Sample,
    alpha: f64,
) -> Result<JointComparison, Error> {
    edf::check_alpha(alpha)?;
    let own = prepare(report, sample)?;
    let projections = report.projector().project(&own, 0)?;
    decide(
        report,
        &projections,
        &constant_distances(report, &own, 0)?,
        alpha,
    )
}

/// The comparison of two samples by the test `joint`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JointSamples {
    /// The largest statistic of Kolmogorov and Smirnov over the directions.
    pub statistic: f64,
    /// The direction of the largest statistic.
    pub direction: usize,
    /// The estimate of the energy distance of the standardized replicates.
    pub energy: f64,
    /// The smallest p-value of the directions, adjusted by the procedure of Holm.
    pub p_value: f64,
    /// How the p-values were computed: exact for samples of one size.
    pub p_value_method: edf::PValueMethod,
    /// The dimension of the projection: the cells with a variance in the pooled sample.
    pub dimension: usize,
    /// The statistic of every direction.
    pub directions: Vec<f64>,
}

/// Compares two samples of the same variables and times by the test `joint`, with
/// `directions` directions of `seed`.
///
/// The constants of the standardization are the mean and the standard deviation of the
/// pooled sample. They do not depend on which replicate is in which sample, so under the
/// null hypothesis the two samples are exchangeable given the constants, and the p-values
/// hold. A cell without variance in the pooled sample is equal in both samples and left
/// out.
///
/// # Errors
///
/// If the samples differ in their variables or times, one is empty, or there is no
/// direction.
pub fn samples(
    a: &Sample,
    b: &Sample,
    directions: usize,
    seed: u64,
) -> Result<JointSamples, Error> {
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
    if directions == 0 {
        return Err(Error::invalid("the test needs a direction"));
    }
    let pairs: Vec<(&Vec<f64>, &Vec<f64>)> = a.cells().iter().zip(b.cells()).collect();
    let (means, stdevs): (Vec<f64>, Vec<f64>) = crate::map_cells(&pairs, |(a, b)| {
        let pooled: Vec<f64> = a.iter().chain(b.iter()).copied().collect();
        ecf::mean_stdev(&pooled)
    })
    .into_iter()
    .unzip();
    let projector = Projector::new(directions, seed, a.variables().len(), means, stdevs)?;
    let dimension = projector.dimension();
    let (rows_a, rows_b) = (
        sorted_rows(&projector.project(a, 0)?, a.size()),
        sorted_rows(&projector.project(b, 0)?, b.size()),
    );
    let pairs: Vec<(&Vec<f64>, &Vec<f64>)> = rows_a.iter().zip(&rows_b).collect();
    let pieces = crate::map_cells(&pairs, |(a, b)| {
        (edf::ks_statistic(a, b), edf::energy_distance(a, b))
    });
    let statistics: Vec<f64> = pieces.iter().map(|piece| piece.0).collect();
    let p_values: Vec<f64> = statistics
        .iter()
        .map(|d| edf::ks_p_value(*d, a.size(), b.size()))
        .collect();
    let adjusted = edf::holm(&p_values);
    let mut worst = 0;
    for index in 0..statistics.len() {
        if statistics[index] > statistics[worst] {
            worst = index;
        }
    }
    Ok(JointSamples {
        statistic: statistics.get(worst).copied().unwrap_or(0.0),
        direction: worst,
        energy: if pieces.is_empty() {
            0.0
        } else {
            Projector::gamma(dimension) * pieces.iter().map(|piece| piece.1).sum::<f64>()
                / pieces.len() as f64
        },
        p_value: adjusted.get(worst).copied().unwrap_or(1.0),
        p_value_method: edf::ks_p_method(a.size(), b.size()),
        dimension,
        directions: statistics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A random walk of three steps and a count, at three times: the cells of the walk
    /// depend on each other. `independent` draws every time anew with the same marginals.
    fn sample(n: usize, seed: u64, shift: f64, independent: bool) -> Sample {
        let mut sample = Sample::new(vec!["x".into(), "k".into()], vec![0.0, 1.0, 2.0]).unwrap();
        let mut stream = Stream::new(seed);
        for _ in 0..n {
            let a = stream.normal();
            let (b, c) = if independent {
                (2f64.sqrt() * stream.normal(), 3f64.sqrt() * stream.normal())
            } else {
                let b = a + stream.normal();
                (b, b + stream.normal())
            };
            let k = stream.below(5) as f64;
            sample
                .push(&[a + shift, 7.0, b + shift, k, c + shift, k + 1.0])
                .unwrap();
        }
        sample
    }

    fn options() -> JointOptions {
        JointOptions {
            // a tolerance which the samples of 2000 replicates of the tests support
            tolerance: 0.06,
            directions: 16,
            calibration: 500,
            ..JointOptions::default()
        }
    }

    fn report(seed: u64) -> JointReport {
        JointReport::new(
            &sample(500, seed + 1000, 0.0, false),
            &sample(2000, seed, 0.0, false),
            &options(),
        )
        .unwrap()
    }

    #[test]
    fn the_factor_of_the_dimension_follows_its_recurrence() {
        let pi = std::f64::consts::PI;
        assert_eq!(Projector::gamma(1), 1.0);
        assert_eq!(Projector::gamma(2), pi / 2.0);
        assert_eq!(Projector::gamma(3), 2.0);
        assert!((Projector::gamma(4) - 0.75 * pi).abs() < 1e-15);
        // sqrt(pi) Gamma((d + 1) / 2) / Gamma(d / 2) approaches sqrt(pi d / 2)
        let d = 2000;
        let limit = (pi * d as f64 / 2.0).sqrt();
        assert!((Projector::gamma(d) / limit - 1.0).abs() < 1e-3);
        assert_eq!(Projector::gamma(0), 0.0);
    }

    #[test]
    fn the_directions_are_unit_vectors_of_the_seed() {
        let projector =
            Projector::new(4, 7, 2, vec![0.0; 6], vec![1.0, 0.0, 1.0, 2.0, 1.0, 1.0]).unwrap();
        assert_eq!(projector.dimension(), 5);
        assert_eq!(projector.constants(), [1]);
        assert_eq!(projector.hypotheses(), 5);
        let direction = projector.direction(0);
        assert_eq!(direction.len(), 5);
        assert!((direction.iter().map(|u| u * u).sum::<f64>() - 1.0).abs() < 1e-15);
        assert_eq!(direction, projector.direction(0));
        assert_ne!(direction, projector.direction(1));
        let other = Projector {
            seed: 8,
            ..projector.clone()
        };
        assert_ne!(direction, other.direction(0));
        // the mean modulus of a coordinate is the inverse of the factor of the dimension
        let many = Projector::new(1, 0, 3, vec![0.0; 3], vec![1.0; 3]).unwrap();
        let mean = (0..20000)
            .map(|index| many.direction(index)[0].abs())
            .sum::<f64>()
            / 20000.0;
        assert!((mean * Projector::gamma(3) - 1.0).abs() < 0.02, "{mean}");
    }

    #[test]
    fn the_projections_of_the_parts_add_up_to_the_ones_of_the_whole() {
        let sample = sample(300, 1, 0.0, false);
        let (means, stdevs) = calibrate(&sample).unwrap();
        assert_eq!(stdevs[1], 0.0);
        let projector = Projector::new(8, 3, 2, means, stdevs).unwrap();
        let whole = projector.project(&sample, 0).unwrap();
        assert_eq!(whole.len(), 8 * 300);
        for cut in [1, 2] {
            // in both orders: the sums are exact
            let mut total = projector.project(&sample.part(0..cut), 0).unwrap();
            add(
                &mut total,
                &projector.project(&sample.part(cut..3), cut).unwrap(),
            )
            .unwrap();
            assert_eq!(total, whole);
            let mut total = projector.project(&sample.part(cut..3), cut).unwrap();
            add(
                &mut total,
                &projector.project(&sample.part(0..cut), 0).unwrap(),
            )
            .unwrap();
            assert_eq!(total, whole);
        }
        // the projection by its definition, to the grid of the sums
        let direction = projector.direction(5);
        let mut expected = 0.0;
        let mut coordinate = 0;
        for cell in 0..6 {
            if projector.stdevs[cell] > 0.0 {
                expected += (sample.cells()[cell][17] - projector.means[cell])
                    / projector.stdevs[cell]
                    * direction[coordinate];
                coordinate += 1;
            }
        }
        assert!((whole[5 * 300 + 17] - expected).abs() < 1e-9);
        // a multiple of the grid
        assert_eq!((whole[5 * 300 + 17] * GRID).fract(), 0.0);
        assert_eq!(grid(0.5 / GRID, 1.0), 0.0);
        assert_eq!(grid(1.5 / GRID, 1.0), 2.0 / GRID);
        assert_eq!(grid(-7.25, 2.0), -2.0);
        assert_eq!(grid(f64::NAN, 2.0), 0.0);
    }

    /// The energy distance of two samples of points by its definition.
    fn energy_direct(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
        let distance = |x: &[f64], y: &[f64]| {
            x.iter()
                .zip(y)
                .map(|(u, v)| (u - v) * (u - v))
                .sum::<f64>()
                .sqrt()
        };
        let mean = |x: &[Vec<f64>], y: &[Vec<f64>]| {
            x.iter()
                .map(|u| y.iter().map(|v| distance(u, v)).sum::<f64>())
                .sum::<f64>()
                / (x.len() * y.len()) as f64
        };
        2.0 * mean(a, b) - mean(a, a) - mean(b, b)
    }

    #[test]
    fn the_sliced_energy_distance_estimates_the_one_of_the_replicates() {
        let (a, b) = (sample(300, 1, 0.0, false), sample(300, 2, 0.5, true));
        let result = samples(&a, &b, 4000, 0).unwrap();
        assert_eq!(result.dimension, 5);
        // the standardized replicates, as points
        let points = |sample: &Sample| -> Vec<Vec<f64>> {
            (0..sample.size())
                .map(|replicate| {
                    (0..6)
                        .filter(|cell| *cell != 1)
                        .map(|cell| {
                            let pooled: Vec<f64> = a.cells()[cell]
                                .iter()
                                .chain(&b.cells()[cell])
                                .copied()
                                .collect();
                            let (mean, stdev) = ecf::mean_stdev(&pooled);
                            (sample.cells()[cell][replicate] - mean) / stdev
                        })
                        .collect()
                })
                .collect()
        };
        let direct = energy_direct(&points(&a), &points(&b));
        assert!(direct > 0.1);
        assert!(
            (result.energy / direct - 1.0).abs() < 0.03,
            "{} {direct}",
            result.energy
        );
        // in one dimension every direction is the axis: the estimate is the energy distance
        let one = |sample: &Sample| {
            let mut one = Sample::new(vec!["x".into()], vec![0.0]).unwrap();
            one.push(sample.cell(2, 0)).unwrap();
            one
        };
        let result = samples(&one(&a), &one(&b), 3, 0).unwrap();
        let line = |sample: &Sample| -> Vec<Vec<f64>> {
            points(sample).into_iter().map(|p| vec![p[3]]).collect()
        };
        let direct = energy_direct(&line(&a), &line(&b));
        assert!(
            (result.energy - direct).abs() < 1e-8,
            "{} {direct}",
            result.energy
        );
    }

    #[test]
    fn a_report_survives_its_json() {
        let report = report(1);
        assert_eq!(report.sample_size, 2000);
        assert_eq!(report.calibration_size, 500);
        assert_eq!(report.projections.len(), 16);
        assert_eq!(report.constants.len(), 1);
        assert_eq!(report.constants[0].values, [7.0]);
        assert!(report.halves.p_value > 0.01 && report.halves.energy.unwrap() >= 0.0);
        let again = JointReport::from_json(&report.to_json()).unwrap();
        assert_eq!(again, report);
        let mut other = report.clone();
        other.stdevs[0] = 0.0;
        assert!(other.validate().is_err());
        let mut other = report.clone();
        other.test = "ks".into();
        assert!(other.validate().is_err());
    }

    #[test]
    fn the_same_distribution_reproduces_a_report() {
        let report = report(1);
        let result = compare(&report, &sample(2000, 2, 0.0, false), 0.05).unwrap();
        assert!(result.reproduced && result.rejected == 0, "{result:?}");
        assert_eq!(result.directions.len(), 16);
        assert_eq!(result.constants.len(), 1);
        assert_eq!(result.dimension, 5);
        assert!(result.energy_low <= result.energy && result.energy <= result.energy_high);
        assert!(result.own.is_some());
    }

    #[test]
    fn another_dependence_of_the_same_marginals_does_not_reproduce_a_report() {
        let report = report(1);
        let other = sample(2000, 2, 0.0, true);
        let result = compare(&report, &other, 0.05).unwrap();
        assert!(!result.reproduced && result.p_value < 1e-3, "{result:?}");
        assert!(result.worst.direction.is_some());
        // the cells have the same distributions: the test of the cells sees no difference
        let cells = ks::KsReport::new(&sample(2000, 1, 0.0, false), &options().ks()).unwrap();
        assert!(ks::compare(&cells, &other, 0.05).unwrap().reproduced);
        // and the energy distance is far above the one of two samples of one distribution
        let same = compare(&report, &sample(2000, 3, 0.0, false), 0.05).unwrap();
        assert!(
            result.energy > 3.0 * same.energy,
            "{} {}",
            result.energy,
            same.energy
        );
    }

    #[test]
    fn a_cell_without_variance_is_tested_by_itself() {
        let report = report(1);
        // the constant cell takes another value in a tenth of the replicates
        let mut other = Sample::new(vec!["x".into(), "k".into()], vec![0.0, 1.0, 2.0]).unwrap();
        let base = sample(2000, 2, 0.0, false);
        for replicate in 0..2000 {
            let mut row: Vec<f64> = base.cells().iter().map(|cell| cell[replicate]).collect();
            if replicate % 10 == 0 {
                row[1] = 8.0;
            }
            other.push(&row).unwrap();
        }
        let result = compare(&report, &other, 0.05).unwrap();
        assert!(!result.reproduced);
        assert_eq!(result.worst.variable.as_deref(), Some("k"));
        assert_eq!(result.worst.time, Some(0.0));
        assert!((result.constants[0].statistic - 0.1).abs() < 1e-15);
        // one replicate of 2000 with another value is no evidence
        let mut other = base.clone();
        other = {
            let mut changed =
                Sample::new(vec!["x".into(), "k".into()], vec![0.0, 1.0, 2.0]).unwrap();
            for replicate in 0..2000 {
                let mut row: Vec<f64> = other.cells().iter().map(|cell| cell[replicate]).collect();
                if replicate == 5 {
                    row[1] = 8.0;
                }
                changed.push(&row).unwrap();
            }
            changed
        };
        assert!(compare(&report, &other, 0.05).unwrap().reproduced);
    }

    #[test]
    fn the_parts_of_a_sample_give_the_report_and_the_test_of_the_whole() {
        let options = options();
        let calibration = sample(500, 1001, 0.0, false);
        let first = sample(2000, 1, 0.0, false);
        let whole = report(1);
        let mut constants = Vec::new();
        let (mut means, mut stdevs) = (Vec::new(), Vec::new());
        for part in [0..2, 2..3] {
            let (m, s) = calibrate(&calibration.part(part)).unwrap();
            means.extend(m);
            stdevs.extend(s);
        }
        let projector = Projector::new(16, 0, 2, means, stdevs).unwrap();
        let mut projections = vec![0.0; 16 * 2000];
        for part in [0..2, 2..3] {
            let piece = first.part(part.clone());
            add(
                &mut projections,
                &projector.project(&piece, part.start).unwrap(),
            )
            .unwrap();
            constants
                .extend(constant_cells(&projector, &piece, part.start, options.knots).unwrap());
        }
        let merged = JointReport::from_parts(
            first.variables().to_vec(),
            first.times().to_vec(),
            500,
            &options,
            &projector,
            &projections,
            constants,
        )
        .unwrap();
        assert_eq!(merged, whole);
        let second = sample(2000, 2, 0.1, false);
        let own = prepare(&whole, &second).unwrap();
        let mut projections = vec![0.0; 16 * 2000];
        let mut statistics = Vec::new();
        for part in [0..1, 1..3] {
            let piece = own.part(part.clone());
            add(
                &mut projections,
                &projector.project(&piece, part.start).unwrap(),
            )
            .unwrap();
            statistics.extend(constant_distances(&whole, &piece, part.start).unwrap());
        }
        assert_eq!(
            decide(&whole, &projections, &statistics, 0.05).unwrap(),
            compare(&whole, &second, 0.05).unwrap()
        );
    }

    struct Walk;

    impl Source for Walk {
        fn extend(&mut self, target: &mut Sample, count: usize) -> Result<(), Error> {
            let all = sample(target.size() + count, 9, 0.0, false);
            let from = target.size();
            for replicate in from..from + count {
                let row: Vec<f64> = all.cells().iter().map(|cell| cell[replicate]).collect();
                target.push(&row)?;
            }
            Ok(())
        }
    }

    #[test]
    fn a_modeler_simulates_the_calibration_and_the_sample_of_the_tolerance() {
        let mut grown = Sample::new(vec!["x".into(), "k".into()], vec![0.0, 1.0, 2.0]).unwrap();
        let options = JointOptions {
            tolerance: 0.1,
            ..options()
        };
        let report = run(&mut Walk, &mut grown, &options).unwrap();
        // 16 directions and one cell without variance: ln(2 * 17 / 0.05) / 0.01
        assert_eq!(report.sample_size, 654);
        assert_eq!(grown.size(), 500 + 654);
        assert_eq!(report.calibration_size, 500);
        let mut cells = Sample::new(vec!["x".into(), "k".into()], vec![0.0, 1.0, 2.0]).unwrap();
        let report = ks::run(&mut Walk, &mut cells, &options.ks()).unwrap();
        assert_eq!(report.sample_size, edf::sample_size(6, 0.1, 0.05).unwrap());
        assert_eq!(cells.size(), report.sample_size);
        assert!(
            JointOptions {
                directions: 0,
                ..options
            }
            .check()
            .is_err()
        );
    }
}
