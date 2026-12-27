//! The tests `ks` and `joint` for Python: distribution functions, their reports and the
//! results of their comparisons.

use efect_core::edf::{self, Edf};
use efect_core::ks::Halves;
use efect_core::{JointComparison, JointOptions, JointReport, KsComparison, KsOptions, KsReport};
use numpy::ndarray::Array2;
use numpy::{IntoPyArray, PyArray1, PyArray2};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use super::{PySample, Values1, analysis_error, cell_values, names, read_file, truth, write_file};

/// The ascending values of an array of one dimension, checked.
fn sorted_values(values: &Values1<'_>) -> PyResult<Vec<f64>> {
    Ok(edf::sorted(&cell_values(values)?))
}

/// The check on the halves of a sample as a dictionary.
fn halves_dict<'py>(py: Python<'py>, halves: &Halves) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("statistic", halves.statistic)?;
    dict.set_item("time", halves.time)?;
    dict.set_item("variable", halves.variable.as_deref())?;
    dict.set_item("direction", halves.direction)?;
    dict.set_item("p_value", halves.p_value)?;
    dict.set_item("energy", halves.energy)?;
    Ok(dict)
}

/// An array of the shape (times, variables) of the values of the cells.
fn cells_array<'py>(
    py: Python<'py>,
    values: Vec<f64>,
    variables: usize,
) -> Bound<'py, PyArray2<f64>> {
    let times = values.len() / variables;
    Array2::from_shape_vec((times, variables), values)
        .expect("a value per cell")
        .into_pyarray(py)
}

/// An empirical distribution function: ascending values with counts.
///
/// The function of `n` values is `F(x) = #{values <= x} / n`. It is stored as ascending
/// knots, each with the number of values above the knot before and up to the knot, so it is
/// known exactly at every knot, also with ties. An exact function has every distinct value
/// as a knot. A compressed one has the smallest value and the values of evenly spaced
/// ranks, and is known between two knots only within the bounds of its values at them.
///
/// Args:
///     values: The values, in any order, of the shape (values,).
///     knots: The largest number of knots of a compressed function. With 0, or for values
///         of no more distinct ones, the function is exact.
///
/// Raises:
///     ValueError: Without values, or for a value which is not finite.
#[pyclass(name = "Edf", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct PyEdf {
    pub inner: Edf,
}

#[pymethods]
impl PyEdf {
    #[new]
    #[pyo3(signature = (values, knots=0))]
    fn new(values: Values1<'_>, knots: usize) -> PyResult<Self> {
        Ok(Self {
            inner: Edf::new(&sorted_values(&values)?, knots),
        })
    }

    /// The knots, ascending, of the shape (knots,).
    #[getter]
    fn values<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.values)
    }

    /// The number of values above the knot before and up to each knot, of the shape (knots,).
    #[getter]
    fn counts<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<u64>> {
        PyArray1::from_slice(py, &self.inner.counts)
    }

    /// Whether the knots are all distinct values.
    #[getter]
    fn exact(&self) -> bool {
        self.inner.exact
    }

    /// The number of values the function is of.
    #[getter]
    fn size(&self) -> u64 {
        self.inner.size()
    }

    /// The largest uncertainty of the function between two knots, a probability.
    ///
    /// It is 0 for an exact function.
    #[getter]
    fn resolution(&self) -> f64 {
        self.inner.resolution()
    }

    /// The value of the function.
    ///
    /// Args:
    ///     x: The argument.
    ///
    /// Returns:
    ///     The share of the values which are at most `x`: exact at a knot and for an
    ///     exact function, else the value at the knot below `x`, a lower bound.
    fn at(&self, x: f64) -> f64 {
        self.inner.at(x)
    }

    /// The statistic of Kolmogorov and Smirnov against the function of a sample.
    ///
    /// Args:
    ///     values: The values of the sample, in any order, of the shape (values,).
    ///
    /// Returns:
    ///     The largest difference of the two functions as a pair: a lower and an upper
    ///     bound, which are equal for an exact function.
    ///
    /// Raises:
    ///     ValueError: Without values, or for a value which is not finite.
    fn ks(&self, values: Values1<'_>) -> PyResult<(f64, f64)> {
        let statistic = self.inner.ks(&sorted_values(&values)?);
        Ok((statistic.lower, statistic.upper))
    }

    /// The energy distance against the function of a sample.
    ///
    /// Args:
    ///     values: The values of the sample, in any order, of the shape (values,).
    ///
    /// Returns:
    ///     `2 * integral (F - G)^2 dx`, the square of `scipy.stats.energy_distance`. A
    ///     compressed function is taken as linear between its knots.
    ///
    /// Raises:
    ///     ValueError: Without values, or for a value which is not finite.
    fn energy(&self, values: Values1<'_>) -> PyResult<f64> {
        Ok(self.inner.energy(&sorted_values(&values)?).value)
    }

    fn __len__(&self) -> usize {
        self.inner.values.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "Edf(size={}, knots={}, exact={})",
            self.inner.size(),
            self.inner.values.len(),
            truth(self.inner.exact)
        )
    }
}

/// The statistic of Kolmogorov and Smirnov of two samples.
///
/// Args:
///     a: The values of one sample, of the shape (values,).
///     b: The values of the other sample, of the shape (values,).
///
/// Returns:
///     The largest difference of the empirical distribution functions of the samples, as
///     `scipy.stats.ks_2samp` gives it.
///
/// Raises:
///     ValueError: Without values, or for a value which is not finite.
#[pyfunction]
pub fn ks_statistic(a: Values1<'_>, b: Values1<'_>) -> PyResult<f64> {
    Ok(edf::ks_statistic(&sorted_values(&a)?, &sorted_values(&b)?))
}

/// The p-value of the statistic of Kolmogorov and Smirnov of two samples.
///
/// It is the probability that the statistic of two samples of one continuous distribution
/// is `statistic` at least. For samples of one size it is exact (Gnedenko and Korolyuk
/// 1951). For two sizes it is the limit distribution of Kolmogorov at
/// `sqrt(n m / (n + m)) * statistic`. With ties the probability is an upper bound.
///
/// Args:
///     statistic: The statistic.
///     n: The size of one sample.
///     m: The size of the other sample. Without, the size `n`.
///
/// Returns:
///     The p-value.
#[pyfunction]
#[pyo3(signature = (statistic, n, m=None))]
pub fn ks_p_value(statistic: f64, n: usize, m: Option<usize>) -> f64 {
    edf::ks_p_value(statistic, n, m.unwrap_or(n))
}

/// The energy distance of two samples of one variable.
///
/// Args:
///     a: The values of one sample, of the shape (values,).
///     b: The values of the other sample, of the shape (values,).
///
/// Returns:
///     `2 E|X - Y| - E|X - X'| - E|Y - Y'|`, which is `2 * integral (F - G)^2 dx` of the
///     empirical distribution functions: the square of `scipy.stats.energy_distance`.
///
/// Raises:
///     ValueError: Without values, or for a value which is not finite.
#[pyfunction]
pub fn energy_distance(a: Values1<'_>, b: Values1<'_>) -> PyResult<f64> {
    Ok(edf::energy_distance(
        &sorted_values(&a)?,
        &sorted_values(&b)?,
    ))
}

/// The p-values adjusted by the procedure of Holm.
///
/// The hypotheses whose adjusted p-value is below a level are rejected with the
/// family-wise error rate of that level, whatever the dependence of the tests.
///
/// Args:
///     p_values: The p-values, of the shape (hypotheses,).
///
/// Returns:
///     The adjusted p-values in the order of `p_values`, of the shape (hypotheses,).
#[pyfunction]
pub fn holm<'py>(py: Python<'py>, p_values: Values1<'py>) -> Bound<'py, PyArray1<f64>> {
    let p_values: Vec<f64> = p_values.as_array().iter().copied().collect();
    edf::holm(&p_values).into_pyarray(py)
}

/// The sample size of a tolerance of distribution functions.
///
/// At this size the statistics of Kolmogorov and Smirnov of `hypotheses` cells or
/// directions of two independent samples of one distribution are all at most `tolerance`
/// with the probability `1 - alpha` at least:
/// `max(458, ceil(ln(2 * hypotheses / alpha) / tolerance**2))`, made even.
///
/// Args:
///     hypotheses: The number of distribution functions which are compared.
///     tolerance: The largest difference of two distribution functions, a probability.
///     alpha: The probability with which two samples may exceed the tolerance.
///
/// Returns:
///     The sample size.
///
/// Raises:
///     ValueError: Without a hypothesis, or for a tolerance or a level outside of 0 to 1.
#[pyfunction]
#[pyo3(signature = (hypotheses, tolerance=0.05, alpha=0.05))]
pub fn sample_size(hypotheses: usize, tolerance: f64, alpha: f64) -> PyResult<usize> {
    edf::sample_size(hypotheses, tolerance, alpha).map_err(analysis_error)
}

/// A report of the test `ks`: the empirical distribution functions of every cell.
///
/// A cell is a time and a variable. The report of a modeler holds the distribution
/// function of every cell of a sample, exactly for a cell of few distinct values and
/// compressed to `knots` values else. It is written by `modeler(..., test="ks")` or
/// `KsReport.from_sample`, and read by `read_report` or `KsReport.from_json`.
#[pyclass(name = "KsReport", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct PyKsReport {
    pub inner: KsReport,
}

#[pymethods]
impl PyKsReport {
    /// The report of a sample.
    ///
    /// Args:
    ///     sample: The sample, as it is: round it before.
    ///     tolerance: The tolerance the report states.
    ///     alpha: The level the report states.
    ///     knots: The largest number of values of a distribution function; 0 stores
    ///         every one exactly.
    ///     sig_figs: The significant figures of the results.
    ///
    /// Returns:
    ///     The report, with the check on the halves of the sample.
    ///
    /// Raises:
    ///     ValueError: For an empty sample, or options which are not usable.
    #[staticmethod]
    #[pyo3(signature = (sample, *, tolerance=0.05, alpha=0.05, knots=200, sig_figs=6))]
    fn from_sample(
        py: Python<'_>,
        sample: &PySample,
        tolerance: f64,
        alpha: f64,
        knots: usize,
        sig_figs: u32,
    ) -> PyResult<Self> {
        let options = KsOptions {
            tolerance,
            alpha,
            knots,
            sig_figs,
        };
        let sample = &sample.inner;
        crate::detached(py, || KsReport::new(sample, &options))
            .map(|inner| Self { inner })
            .map_err(analysis_error)
    }

    /// Reads the JSON text of a report.
    ///
    /// Args:
    ///     text: The JSON text, as `to_json` writes it.
    ///
    /// Returns:
    ///     The report.
    ///
    /// Raises:
    ///     ValueError: For a text which is no JSON of a complete and consistent report.
    #[staticmethod]
    fn from_json(py: Python<'_>, text: &str) -> PyResult<Self> {
        crate::detached(py, || KsReport::from_json(text))
            .map(|inner| Self { inner })
            .map_err(analysis_error)
    }

    /// The JSON text of the report.
    ///
    /// Returns:
    ///     The JSON text. Its doubles are read back to the bit.
    fn to_json(&self, py: Python<'_>) -> String {
        crate::detached(py, || self.inner.to_json())
    }

    /// Reads the JSON file of a report.
    ///
    /// Args:
    ///     path: The file.
    ///
    /// Returns:
    ///     The report.
    ///
    /// Raises:
    ///     ValueError: For a file which is no JSON of a complete and consistent report.
    ///     OSError: If the file cannot be read.
    #[staticmethod]
    fn read(py: Python<'_>, path: std::path::PathBuf) -> PyResult<Self> {
        Self::from_json(py, &read_file(&path)?)
    }

    /// Writes the JSON file of the report.
    ///
    /// Args:
    ///     path: The file.
    ///
    /// Raises:
    ///     OSError: If the file cannot be written.
    fn write(&self, py: Python<'_>, path: std::path::PathBuf) -> PyResult<()> {
        write_file(&path, &self.to_json(py))
    }

    /// The test of the report, `"ks"`.
    #[getter]
    fn test(&self) -> &str {
        &self.inner.test
    }

    /// The version of the format of the report.
    #[getter]
    fn version(&self) -> u32 {
        self.inner.version
    }

    /// The names of the variables.
    #[getter]
    fn variable_names(&self) -> Vec<String> {
        self.inner.variable_names.clone()
    }

    /// The simulation times, of the shape (times,).
    #[getter]
    fn simulation_times<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.simulation_times)
    }

    /// The number of replicates the distribution functions are of.
    ///
    /// A curator simulates as many.
    #[getter]
    fn sample_size(&self) -> usize {
        self.inner.sample_size
    }

    /// The significant figures the results were rounded to.
    #[getter]
    fn sig_figs(&self) -> u32 {
        self.inner.sig_figs
    }

    /// The tolerance the sample size follows from.
    #[getter]
    fn tolerance(&self) -> f64 {
        self.inner.tolerance
    }

    /// The level the sample size follows from.
    #[getter]
    fn alpha(&self) -> f64 {
        self.inner.alpha
    }

    /// The largest number of values of a distribution function, 0 for exact ones.
    #[getter]
    fn knots(&self) -> usize {
        self.inner.knots
    }

    /// The largest uncertainty of a compressed distribution function, a probability.
    #[getter]
    fn resolution(&self) -> f64 {
        self.inner.resolution
    }

    /// The check on the halves of the sample.
    ///
    /// A dictionary of the largest statistic of the first half of the replicates against
    /// the second (`statistic`), its cell (`time`, `variable`) and its adjusted p-value
    /// (`p_value`); `direction` and `energy` are `None`.
    #[getter]
    fn halves<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        halves_dict(py, &self.inner.halves)
    }

    /// The distribution function of a cell.
    ///
    /// Args:
    ///     time: The index of the time.
    ///     variable: The index of the variable.
    ///
    /// Returns:
    ///     The distribution function.
    ///
    /// Raises:
    ///     ValueError: For an index which is none of the report.
    fn distribution(&self, time: usize, variable: usize) -> PyResult<PyEdf> {
        if time >= self.inner.simulation_times.len() || variable >= self.inner.variable_names.len()
        {
            return Err(PyValueError::new_err(
                "the time or the variable is none of the report",
            ));
        }
        Ok(PyEdf {
            inner: self.inner.distribution(time, variable).clone(),
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "KsReport(variables={}, times={}, sample_size={}, tolerance={:?})",
            names(&self.inner.variable_names),
            self.inner.simulation_times.len(),
            self.inner.sample_size,
            self.inner.tolerance
        )
    }
}

/// A report of the test `joint`: the distribution functions of projections of replicates.
///
/// A replicate, with all its variables and times, is projected on directions drawn from
/// a seed, after every cell is standardized with the mean and the standard deviation of
/// calibration replicates. The report holds the distribution function of the projections
/// on every direction and what a curator needs to project in the same way. It is written
/// by `modeler(..., test="joint")` or `JointReport.from_sample`, and read by `read_report`
/// or `JointReport.from_json`.
#[pyclass(name = "JointReport", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
pub struct PyJointReport {
    pub inner: JointReport,
}

#[pymethods]
impl PyJointReport {
    /// The report of a sample.
    ///
    /// Args:
    ///     calibration: The calibration replicates, which give the constants of the
    ///         standardization. They are other replicates than the ones of `sample`.
    ///     sample: The sample, as it is: round it before.
    ///     tolerance: The tolerance the report states.
    ///     alpha: The level the report states.
    ///     knots: The largest number of values of a distribution function; 0 stores
    ///         every one exactly.
    ///     sig_figs: The significant figures of the results.
    ///     directions: The number of directions.
    ///     seed: The seed of the directions.
    ///
    /// Returns:
    ///     The report, with the check on the halves of the sample.
    ///
    /// Raises:
    ///     ValueError: For samples which do not fit, or options which are not usable.
    #[staticmethod]
    #[pyo3(signature = (
        calibration,
        sample,
        *,
        tolerance=0.05,
        alpha=0.05,
        knots=200,
        sig_figs=6,
        directions=64,
        seed=0,
    ))]
    #[expect(clippy::too_many_arguments, reason = "the options as keywords")]
    fn from_sample(
        py: Python<'_>,
        calibration: &PySample,
        sample: &PySample,
        tolerance: f64,
        alpha: f64,
        knots: usize,
        sig_figs: u32,
        directions: usize,
        seed: u64,
    ) -> PyResult<Self> {
        let options = JointOptions {
            tolerance,
            alpha,
            knots,
            sig_figs,
            directions,
            calibration: calibration.inner.size(),
            seed,
        };
        let (calibration, sample) = (&calibration.inner, &sample.inner);
        crate::detached(py, || JointReport::new(calibration, sample, &options))
            .map(|inner| Self { inner })
            .map_err(analysis_error)
    }

    /// Reads the JSON text of a report.
    ///
    /// Args:
    ///     text: The JSON text, as `to_json` writes it.
    ///
    /// Returns:
    ///     The report.
    ///
    /// Raises:
    ///     ValueError: For a text which is no JSON of a complete and consistent report.
    #[staticmethod]
    fn from_json(py: Python<'_>, text: &str) -> PyResult<Self> {
        crate::detached(py, || JointReport::from_json(text))
            .map(|inner| Self { inner })
            .map_err(analysis_error)
    }

    /// The JSON text of the report.
    ///
    /// Returns:
    ///     The JSON text. Its doubles are read back to the bit.
    fn to_json(&self, py: Python<'_>) -> String {
        crate::detached(py, || self.inner.to_json())
    }

    /// Reads the JSON file of a report.
    ///
    /// Args:
    ///     path: The file.
    ///
    /// Returns:
    ///     The report.
    ///
    /// Raises:
    ///     ValueError: For a file which is no JSON of a complete and consistent report.
    ///     OSError: If the file cannot be read.
    #[staticmethod]
    fn read(py: Python<'_>, path: std::path::PathBuf) -> PyResult<Self> {
        Self::from_json(py, &read_file(&path)?)
    }

    /// Writes the JSON file of the report.
    ///
    /// Args:
    ///     path: The file.
    ///
    /// Raises:
    ///     OSError: If the file cannot be written.
    fn write(&self, py: Python<'_>, path: std::path::PathBuf) -> PyResult<()> {
        write_file(&path, &self.to_json(py))
    }

    /// The test of the report, `"joint"`.
    #[getter]
    fn test(&self) -> &str {
        &self.inner.test
    }

    /// The version of the format of the report.
    #[getter]
    fn version(&self) -> u32 {
        self.inner.version
    }

    /// The names of the variables.
    #[getter]
    fn variable_names(&self) -> Vec<String> {
        self.inner.variable_names.clone()
    }

    /// The simulation times, of the shape (times,).
    #[getter]
    fn simulation_times<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.simulation_times)
    }

    /// The number of replicates the distribution functions are of.
    ///
    /// A curator simulates as many.
    #[getter]
    fn sample_size(&self) -> usize {
        self.inner.sample_size
    }

    /// The significant figures the results were rounded to.
    #[getter]
    fn sig_figs(&self) -> u32 {
        self.inner.sig_figs
    }

    /// The tolerance the sample size follows from.
    #[getter]
    fn tolerance(&self) -> f64 {
        self.inner.tolerance
    }

    /// The level the sample size follows from.
    #[getter]
    fn alpha(&self) -> f64 {
        self.inner.alpha
    }

    /// The largest number of values of a distribution function, 0 for exact ones.
    #[getter]
    fn knots(&self) -> usize {
        self.inner.knots
    }

    /// The largest uncertainty of a compressed distribution function, a probability.
    #[getter]
    fn resolution(&self) -> f64 {
        self.inner.resolution
    }

    /// The check on the halves of the sample.
    ///
    /// A dictionary of the largest statistic of the first half of the replicates against
    /// the second (`statistic`), its direction (`direction`) or its cell without variance
    /// (`time`, `variable`), its adjusted p-value (`p_value`) and the energy distance of
    /// the halves (`energy`).
    #[getter]
    fn halves<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        halves_dict(py, &self.inner.halves)
    }

    /// The number of calibration replicates the constants are of.
    #[getter]
    fn calibration_size(&self) -> usize {
        self.inner.calibration_size
    }

    /// The number of directions.
    #[getter]
    fn directions(&self) -> usize {
        self.inner.directions
    }

    /// The seed of the directions.
    #[getter]
    fn seed(&self) -> u64 {
        self.inner.seed
    }

    /// The dimension of the projection: the number of cells with a variance.
    #[getter]
    fn dimension(&self) -> usize {
        self.inner.projector().dimension()
    }

    /// The mean of every cell in the calibration, of the shape (times, variables).
    #[getter]
    fn means<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f64>> {
        cells_array(
            py,
            self.inner.means.clone(),
            self.inner.variable_names.len(),
        )
    }

    /// The standard deviation of every cell in the calibration, of the shape (times, variables).
    ///
    /// A cell of the standard deviation 0 is not projected and is tested by itself.
    #[getter]
    fn stdevs<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f64>> {
        cells_array(
            py,
            self.inner.stdevs.clone(),
            self.inner.variable_names.len(),
        )
    }

    /// The distribution function of the projections on a direction.
    ///
    /// Args:
    ///     direction: The index of the direction.
    ///
    /// Returns:
    ///     The distribution function.
    ///
    /// Raises:
    ///     ValueError: For an index which is none of the report.
    fn projection(&self, direction: usize) -> PyResult<PyEdf> {
        self.inner
            .projections
            .get(direction)
            .map(|inner| PyEdf {
                inner: inner.clone(),
            })
            .ok_or_else(|| PyValueError::new_err("the direction is none of the report"))
    }

    /// The direction of an index.
    ///
    /// Args:
    ///     direction: The index of the direction.
    ///
    /// Returns:
    ///     The unit vector of the direction, of the shape (dimension,): its coordinates
    ///     are the cells with a variance, in the order of the times and within a time of
    ///     the variables.
    fn direction<'py>(&self, py: Python<'py>, direction: usize) -> Bound<'py, PyArray1<f64>> {
        self.inner.projector().direction(direction).into_pyarray(py)
    }

    /// The projections of the replicates of a sample.
    ///
    /// Args:
    ///     sample: A sample of the variables and the times of the report, as it is.
    ///
    /// Returns:
    ///     The projections, of the shape (directions, replicates).
    ///
    /// Raises:
    ///     ValueError: For a sample of other variables or times.
    fn project<'py>(
        &self,
        py: Python<'py>,
        sample: &PySample,
    ) -> PyResult<Bound<'py, PyArray2<f64>>> {
        let sample = &sample.inner;
        if sample.variables() != self.inner.variable_names
            || sample.times() != self.inner.simulation_times
        {
            return Err(PyValueError::new_err(
                "the sample has other variables or times than the report",
            ));
        }
        let projector = self.inner.projector();
        let projections =
            crate::detached(py, || projector.project(sample, 0)).map_err(analysis_error)?;
        let rows = projector.tested_directions();
        Ok(Array2::from_shape_vec((rows, sample.size()), projections)
            .expect("a projection per direction and replicate")
            .into_pyarray(py))
    }

    fn __repr__(&self) -> String {
        format!(
            "JointReport(variables={}, times={}, sample_size={}, directions={}, tolerance={:?})",
            names(&self.inner.variable_names),
            self.inner.simulation_times.len(),
            self.inner.sample_size,
            self.inner.directions,
            self.inner.tolerance
        )
    }
}

/// The result of the test of a curator against a report of the test `ks`.
#[pyclass(name = "KsComparison", module = "efect", frozen)]
pub struct PyKsComparison {
    pub inner: KsComparison,
}

#[pymethods]
impl PyKsComparison {
    /// The largest statistic of Kolmogorov and Smirnov over the cells.
    ///
    /// Of a compressed distribution function it is the lower bound, which the p-value is
    /// of.
    #[getter]
    fn statistic(&self) -> f64 {
        self.inner.statistic
    }

    /// The largest upper bound of the statistic over the cells.
    #[getter]
    fn upper(&self) -> f64 {
        self.inner.upper
    }

    /// The time of the cell which differs most.
    #[getter]
    fn time(&self) -> f64 {
        self.inner.time
    }

    /// The variable of the cell which differs most.
    #[getter]
    fn variable(&self) -> &str {
        &self.inner.variable
    }

    /// The smallest p-value of the cells, adjusted by the procedure of Holm.
    #[getter]
    fn p_value(&self) -> f64 {
        self.inner.p_value
    }

    /// The significance level.
    #[getter]
    fn alpha(&self) -> f64 {
        self.inner.alpha
    }

    /// Whether the report is reproduced: no cell is rejected.
    #[getter]
    fn reproduced(&self) -> bool {
        self.inner.reproduced
    }

    /// The number of cells which are rejected.
    #[getter]
    fn rejected(&self) -> usize {
        self.inner.rejected
    }

    /// The tolerance of the report.
    #[getter]
    fn tolerance(&self) -> f64 {
        self.inner.tolerance
    }

    /// Whether the largest difference is within the tolerance for certain: `upper` is.
    #[getter]
    fn within_tolerance(&self) -> bool {
        self.inner.within_tolerance
    }

    /// Whether the largest difference exceeds the tolerance for certain: `statistic` does.
    ///
    /// Two samples of the model of the reported size do so with the probability of the
    /// level of the report at most. When neither this nor `within_tolerance` holds, the
    /// compressed distribution functions of the report do not resolve the tolerance.
    #[getter]
    fn exceeds_tolerance(&self) -> bool {
        self.inner.exceeds_tolerance
    }

    /// The sample size of the report and of the curator's sample.
    #[getter]
    fn sample_size(&self) -> usize {
        self.inner.sample_size
    }

    /// The largest statistic of every variable, of the shape (variables,).
    #[getter]
    fn variable_statistics<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.variable_statistics)
    }

    /// The statistic of every cell, of the shape (times, variables).
    #[getter]
    fn statistics<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f64>> {
        let values = self.inner.cells.iter().map(|test| test.statistic).collect();
        cells_array(py, values, self.inner.variable_statistics.len())
    }

    /// The p-value of every cell, of the shape (times, variables).
    #[getter]
    fn p_values<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f64>> {
        let values = self.inner.cells.iter().map(|test| test.p_value).collect();
        cells_array(py, values, self.inner.variable_statistics.len())
    }

    /// The adjusted p-value of every cell, of the shape (times, variables).
    #[getter]
    fn adjusted<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f64>> {
        let values = self.inner.cells.iter().map(|test| test.adjusted).collect();
        cells_array(py, values, self.inner.variable_statistics.len())
    }

    fn __repr__(&self) -> String {
        format!(
            "KsComparison(statistic={:?}, p_value={:?}, reproduced={}, variable='{}', time={:?})",
            self.inner.statistic,
            self.inner.p_value,
            truth(self.inner.reproduced),
            self.inner.variable,
            self.inner.time
        )
    }
}

/// The result of the test of a curator against a report of the test `joint`.
#[pyclass(name = "JointComparison", module = "efect", frozen)]
pub struct PyJointComparison {
    pub inner: JointComparison,
}

#[pymethods]
impl PyJointComparison {
    /// The largest statistic of Kolmogorov and Smirnov over the hypotheses.
    ///
    /// The hypotheses are the directions and the cells without variance.
    #[getter]
    fn statistic(&self) -> f64 {
        self.inner.statistic
    }

    /// The largest upper bound of the statistic.
    #[getter]
    fn upper(&self) -> f64 {
        self.inner.upper
    }

    /// The estimate of the energy distance of the standardized replicates.
    ///
    /// It is the mean of the energy distances of the projections times the factor of the
    /// dimension.
    #[getter]
    fn energy(&self) -> f64 {
        self.inner.energy
    }

    /// The lower end of the interval which holds the estimate of exact distribution functions.
    #[getter]
    fn energy_low(&self) -> f64 {
        self.inner.energy_low
    }

    /// The upper end of that interval.
    #[getter]
    fn energy_high(&self) -> f64 {
        self.inner.energy_high
    }

    /// The direction which differs most, or `None` if a cell without variance does.
    #[getter]
    fn direction(&self) -> Option<usize> {
        self.inner.worst.direction
    }

    /// The time of the cell without variance which differs most, or `None`.
    #[getter]
    fn time(&self) -> Option<f64> {
        self.inner.worst.time
    }

    /// The variable of the cell without variance which differs most, or `None`.
    #[getter]
    fn variable(&self) -> Option<&str> {
        self.inner.worst.variable.as_deref()
    }

    /// The smallest p-value of the hypotheses, adjusted by the procedure of Holm.
    #[getter]
    fn p_value(&self) -> f64 {
        self.inner.p_value
    }

    /// The significance level.
    #[getter]
    fn alpha(&self) -> f64 {
        self.inner.alpha
    }

    /// Whether the report is reproduced: no hypothesis is rejected.
    #[getter]
    fn reproduced(&self) -> bool {
        self.inner.reproduced
    }

    /// The number of hypotheses which are rejected.
    #[getter]
    fn rejected(&self) -> usize {
        self.inner.rejected
    }

    /// The tolerance of the report.
    #[getter]
    fn tolerance(&self) -> f64 {
        self.inner.tolerance
    }

    /// Whether the largest difference is within the tolerance for certain: `upper` is.
    #[getter]
    fn within_tolerance(&self) -> bool {
        self.inner.within_tolerance
    }

    /// Whether the largest difference exceeds the tolerance for certain: `statistic` does.
    ///
    /// Two samples of the model of the reported size do so with the probability of the
    /// level of the report at most. When neither this nor `within_tolerance` holds, the
    /// compressed distribution functions of the report do not resolve the tolerance.
    #[getter]
    fn exceeds_tolerance(&self) -> bool {
        self.inner.exceeds_tolerance
    }

    /// The sample size of the report and of the curator's sample.
    #[getter]
    fn sample_size(&self) -> usize {
        self.inner.sample_size
    }

    /// The dimension of the projection.
    #[getter]
    fn dimension(&self) -> usize {
        self.inner.dimension
    }

    /// The statistic of every direction, of the shape (directions,).
    #[getter]
    fn statistics<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        self.inner
            .directions
            .iter()
            .map(|test| test.statistic)
            .collect::<Vec<_>>()
            .into_pyarray(py)
    }

    /// The adjusted p-value of every direction, of the shape (directions,).
    #[getter]
    fn adjusted<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        self.inner
            .directions
            .iter()
            .map(|test| test.adjusted)
            .collect::<Vec<_>>()
            .into_pyarray(py)
    }

    /// The energy distance of the projections of every direction, of the shape (directions,).
    #[getter]
    fn energies<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.energies)
    }

    fn __repr__(&self) -> String {
        format!(
            "JointComparison(statistic={:?}, energy={:?}, p_value={:?}, reproduced={})",
            self.inner.statistic,
            self.inner.energy,
            self.inner.p_value,
            truth(self.inner.reproduced)
        )
    }
}

/// The outcome of the workflow of a modeler with the tests `ks` and `joint`.
#[pyclass(name = "DistributionOutcome", module = "efect", frozen)]
pub(crate) struct PyDistributionOutcome {
    pub(crate) report: Py<PyAny>,
    pub(crate) sample: Py<PySample>,
    pub(crate) consistent: bool,
}

#[pymethods]
impl PyDistributionOutcome {
    /// The report: a `KsReport` or a `JointReport`.
    #[getter]
    fn report(&self, py: Python<'_>) -> Py<PyAny> {
        self.report.clone_ref(py)
    }

    /// The sample, rounded to the significant figures.
    ///
    /// Of the test `ks` it is the sample of the report. Of the test `joint` it is the
    /// calibration replicates followed by the sample of the report.
    #[getter]
    fn sample(&self, py: Python<'_>) -> Py<PySample> {
        self.sample.clone_ref(py)
    }

    /// Whether the halves of the sample agree.
    ///
    /// It is the check on the halves of the report: `False` if they differ more than
    /// halves of independent replicates do at the level of the report.
    #[getter]
    fn accepted(&self) -> bool {
        self.consistent
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        format!(
            "DistributionOutcome(accepted={}, size={})",
            truth(self.consistent),
            self.sample.borrow(py).inner.size()
        )
    }
}

/// Compares two samples of the same variables and times by the test `ks` or `joint`.
///
/// With the test `ks` every cell is compared by the statistic of Kolmogorov and Smirnov.
/// With the test `joint` the replicates are standardized with the mean and the standard
/// deviation of the pooled sample and projected on directions, and every direction is
/// compared. The p-values are adjusted by the procedure of Holm.
///
/// Args:
///     a: One sample.
///     b: The other sample.
///     test: `"ks"` or `"joint"`.
///     directions: The number of directions of the test `joint`.
///     seed: The seed of the directions of the test `joint`.
///
/// Returns:
///     A dictionary of the largest statistic (`statistic`), the smallest adjusted
///     p-value (`p_value`) and how the p-values were computed (`p_value_method`:
///     `"exact"` for samples of one size, `"asymptotic"` else). The test `ks` adds the
///     cell of the largest difference (`time`, `variable`) and the statistic of every
///     cell (`statistics`, of the shape (times, variables)). The test `joint` adds the
///     direction of the largest statistic (`direction`), the estimate of the energy
///     distance (`energy`), the dimension (`dimension`) and the statistic of every
///     direction (`statistics`, of the shape (directions,)).
///
/// Raises:
///     ValueError: If the samples differ in their variables or times, one is empty, or
///         the test is not known.
#[pyfunction]
#[pyo3(signature = (a, b, *, test="ks", directions=64, seed=0))]
pub fn compare_samples<'py>(
    py: Python<'py>,
    a: &PySample,
    b: &PySample,
    test: &str,
    directions: usize,
    seed: u64,
) -> PyResult<Bound<'py, PyDict>> {
    let (a, b) = (&a.inner, &b.inner);
    let dict = PyDict::new(py);
    let method = |method: edf::PValueMethod| match method {
        edf::PValueMethod::Exact => "exact",
        edf::PValueMethod::Asymptotic => "asymptotic",
    };
    match test {
        "ks" => {
            let result =
                crate::detached(py, || efect_core::ks::samples(a, b)).map_err(analysis_error)?;
            dict.set_item("statistic", result.statistic)?;
            dict.set_item("p_value", result.p_value)?;
            dict.set_item("p_value_method", method(result.p_value_method))?;
            dict.set_item("time", result.time)?;
            dict.set_item("variable", result.variable)?;
            dict.set_item(
                "statistics",
                cells_array(py, result.cells, a.variables().len()),
            )?;
        }
        "joint" => {
            let result = crate::detached(py, || efect_core::joint::samples(a, b, directions, seed))
                .map_err(analysis_error)?;
            dict.set_item("statistic", result.statistic)?;
            dict.set_item("p_value", result.p_value)?;
            dict.set_item("p_value_method", method(result.p_value_method))?;
            dict.set_item("direction", result.direction)?;
            dict.set_item("energy", result.energy)?;
            dict.set_item("dimension", result.dimension)?;
            dict.set_item("statistics", result.directions.into_pyarray(py))?;
        }
        other => {
            return Err(PyValueError::new_err(format!(
                "the test {other} is not known: \"ks\" or \"joint\""
            )));
        }
    }
    Ok(dict)
}

/// Reads the JSON file of a report of any test.
///
/// Args:
///     path: The file.
///
/// Returns:
///     An `EfectReport`, a `KsReport` or a `JointReport`: a report names its test in its
///     field `test`, and a report without it is the EFECT report of libSSR.
///
/// Raises:
///     ValueError: For a file which is no JSON of a complete and consistent report.
///     OSError: If the file cannot be read.
#[pyfunction]
pub fn read_report(py: Python<'_>, path: std::path::PathBuf) -> PyResult<Py<PyAny>> {
    let text = read_file(&path)?;
    let report =
        crate::detached(py, || efect_core::Report::from_json(&text)).map_err(analysis_error)?;
    Ok(match report {
        efect_core::Report::Efect(inner) => Py::new(py, super::PyEfectReport { inner })?.into_any(),
        efect_core::Report::Ks(inner) => Py::new(py, PyKsReport { inner })?.into_any(),
        efect_core::Report::Joint(inner) => Py::new(py, PyJointReport { inner })?.into_any(),
    })
}
