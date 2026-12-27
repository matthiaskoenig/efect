//! The python bindings of efect.
//!
//! The classes and functions of `efect._core` wrap the ones of `efect-core` and `efect-sim`:
//! the numbers of a sample, an ECF or a report cross the boundary as numpy arrays of doubles,
//! and everything else as plain Python values. `python/efect/__init__.py` exports them as the
//! package `efect`, and `python/efect/_core.pyi` holds their types.
//!
//! The simulations and the tests for reproducibility run with the interpreter detached: they
//! take seconds to minutes and touch no Python object, so the other threads of the process
//! go on. The interpreter is held only where a Python callable is the source of the
//! replicates or receives the progress.
//!
//! The doc comments of the items are the docstrings a Python reader sees, so they are written
//! for Python: in the style of Google, with the shapes of the arrays.

use std::path::PathBuf;
use std::sync::{Arc, PoisonError, RwLock};

mod distribution;

use efect_core::fit::PowerLaw;
use efect_core::{
    CuratorOptions, EcfOptions, EfectReport, ErrorSample, JointOptions, Modeler, ModelerOptions,
    Sample, SamplingOptions, Schedule, SizeTest, ecf, reproducibility,
};
use efect_sim::{Method, NegativePropensity, Setup, Simulator};
use numpy::ndarray::{Array2, Array3, Array4};
use numpy::{
    AllowTypeChange, IntoPyArray, PyArray1, PyArray2, PyArray3, PyArray4, PyArrayLike1,
    PyArrayLike2, PyArrayLike3, PyArrayLike4,
};
use pyo3::exceptions::{PyOSError, PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

/// An array of doubles of one dimension, or anything numpy converts to one.
type Values1<'py> = PyArrayLike1<'py, f64, AllowTypeChange>;
/// An array of doubles of two dimensions, or anything numpy converts to one.
type Values2<'py> = PyArrayLike2<'py, f64, AllowTypeChange>;
/// An array of doubles of three dimensions, or anything numpy converts to one.
type Values3<'py> = PyArrayLike3<'py, f64, AllowTypeChange>;
/// An array of doubles of four dimensions, or anything numpy converts to one.
type Values4<'py> = PyArrayLike4<'py, f64, AllowTypeChange>;

/// The pool of the analysis once [`set_threads`] named a number of threads. Without, the
/// analysis runs on the global pool of rayon: on every CPU.
static POOL: RwLock<Option<Arc<rayon::ThreadPool>>> = RwLock::new(None);

/// The pool of [`set_threads`], if there is one.
fn pool() -> Option<Arc<rayon::ThreadPool>> {
    POOL.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Runs `work`, which touches no Python object, with the interpreter detached and on the
/// threads of [`set_threads`]: the cells of a sample are analysed on as many.
pub(crate) fn detached<T: Send>(py: Python<'_>, work: impl FnOnce() -> T + Send) -> T {
    let pool = pool();
    py.detach(|| match pool {
        Some(pool) => pool.install(work),
        None => work(),
    })
}

/// Sets the number of threads of the package.
///
/// The analysis (the tests for reproducibility, the reports and the comparisons) runs on
/// as many threads, and a `Simulator` created afterwards without `threads` simulates on as
/// many. No result depends on the number.
///
/// Args:
///     threads: The number of threads, 1 or more. `None` is every CPU, the default.
///
/// Raises:
///     ValueError: For fewer than one thread.
///     RuntimeError: If the threads do not start.
#[pyfunction]
#[pyo3(signature = (threads=None))]
fn set_threads(threads: Option<usize>) -> PyResult<()> {
    let pool = match threads {
        None => None,
        Some(0) => return Err(PyValueError::new_err("a thread at least")),
        Some(threads) => Some(Arc::new(
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .map_err(|e| PyRuntimeError::new_err(e.to_string()))?,
        )),
    };
    *POOL.write().unwrap_or_else(PoisonError::into_inner) = pool;
    Ok(())
}

/// The number of threads of the package: the one of `set_threads`, or the CPUs.
///
/// Returns:
///     The number of threads of the analysis, and of a `Simulator` created without
///     `threads`.
#[pyfunction]
fn get_threads() -> usize {
    pool().map_or_else(rayon::current_num_threads, |pool| {
        pool.current_num_threads()
    })
}

/// The replicates a simulator simulates at once, so the values of a large sample are not
/// held twice and an interrupt of the keyboard is seen between them.
const CHUNK: u64 = 4096;

/// An error of the analysis as the exception of Python: data which do not fit are a
/// `ValueError`, a source which fails is a `RuntimeError`.
fn analysis_error(error: efect_core::Error) -> PyErr {
    match error {
        efect_core::Error::Source(_) => PyRuntimeError::new_err(error.to_string()),
        _ => PyValueError::new_err(error.to_string()),
    }
}

/// An error of a simulator as the exception of Python: a setup or a model which is not
/// usable is a `ValueError`, a replicate which fails is a `RuntimeError`.
fn simulator_error(error: efect_sim::Error) -> PyErr {
    match error {
        efect_sim::Error::Replicate { .. } => PyRuntimeError::new_err(error.to_string()),
        _ => PyValueError::new_err(error.to_string()),
    }
}

fn read_file(path: &PathBuf) -> PyResult<String> {
    std::fs::read_to_string(path)
        .map_err(|e| PyOSError::new_err(format!("{}: {e}", path.display())))
}

fn write_file(path: &PathBuf, text: &str) -> PyResult<()> {
    std::fs::write(path, text).map_err(|e| PyOSError::new_err(format!("{}: {e}", path.display())))
}

/// The names as Python prints a list of them.
fn names(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    format!("[{}]", quoted.join(", "))
}

/// A truth value as Python prints it.
fn truth(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// The evaluation of an ECF, checked: the core takes the options as they are.
fn ecf_options(count: usize, periods: f64) -> PyResult<EcfOptions> {
    if count == 0 {
        return Err(PyValueError::new_err("an ECF needs an evaluation"));
    }
    if !(periods > 0.0 && periods.is_finite()) {
        return Err(PyValueError::new_err(
            "the number of periods of an ECF is positive",
        ));
    }
    Ok(EcfOptions { count, periods })
}

fn sampling_options(
    count: usize,
    periods: f64,
    increment: usize,
    tolerance: f64,
    max_evaluations: usize,
    seed: u64,
) -> PyResult<SamplingOptions> {
    Ok(SamplingOptions {
        ecf: ecf_options(count, periods)?,
        increment,
        tolerance,
        max_evaluations,
        seed,
    })
}

/// The values of a sample of one variable at one time, which an ECF is evaluated of.
fn cell_values(values: &Values1<'_>) -> PyResult<Vec<f64>> {
    let values: Vec<f64> = values.as_array().iter().copied().collect();
    if values.is_empty() {
        return Err(PyValueError::new_err("no values"));
    }
    if values.iter().any(|x| !x.is_finite()) {
        return Err(PyValueError::new_err("a value is not finite"));
    }
    Ok(values)
}

/// The values of replicates in the order of a sample, checked against its shape.
fn replicate_values(values: &Values3<'_>, sample: &Sample) -> PyResult<Vec<f64>> {
    let array = values.as_array();
    let (_, times, variables) = array.dim();
    if times != sample.times().len() || variables != sample.variables().len() {
        return Err(PyValueError::new_err(format!(
            "values of the shape {:?} for a sample of {} times and {} variables: \
             the shape is (replicates, times, variables)",
            array.shape(),
            sample.times().len(),
            sample.variables().len()
        )));
    }
    Ok(array.iter().copied().collect())
}

/// The values of replicates as the array of the shape (replicates, times, variables).
fn replicates_array<'py>(
    py: Python<'py>,
    values: Vec<f64>,
    times: usize,
    variables: usize,
) -> Bound<'py, PyArray3<f64>> {
    let replicates = values.len() / (times * variables);
    Array3::from_shape_vec((replicates, times, variables), values)
        .expect("the values of whole replicates")
        .into_pyarray(py)
}

/// A sample of the results of a stochastic simulation.
///
/// A sample holds one value per replicate, simulation time and variable. It starts empty
/// and grows by replicates with `push`.
///
/// Args:
///     variables: The names of the variables, each once.
///     times: The simulation times.
///
/// Raises:
///     ValueError: Without variables or times, with a repeated variable or a time which
///         is not finite.
#[pyclass(name = "Sample", module = "efect", eq)]
#[derive(Clone, PartialEq)]
struct PySample {
    inner: Sample,
}

#[pymethods]
impl PySample {
    #[new]
    fn new(variables: Vec<String>, times: Values1<'_>) -> PyResult<Self> {
        let times = times.as_array().iter().copied().collect();
        Sample::new(variables, times)
            .map(|inner| Self { inner })
            .map_err(analysis_error)
    }

    /// The sample of the values of replicates.
    ///
    /// Args:
    ///     values: The values, of the shape (replicates, times, variables).
    ///     variables: The names of the variables, each once.
    ///     times: The simulation times.
    ///
    /// Returns:
    ///     The sample of the replicates in their order.
    ///
    /// Raises:
    ///     ValueError: If the shape does not fit the variables and the times, or a value
    ///         is not finite.
    #[staticmethod]
    fn from_array(
        values: Values3<'_>,
        variables: Vec<String>,
        times: Values1<'_>,
    ) -> PyResult<Self> {
        let mut sample = Self::new(variables, times)?;
        sample.push(values)?;
        Ok(sample)
    }

    /// Reads a sample of comma separated values.
    ///
    /// The text has the header `replicate,time,<variables>` and one row per replicate
    /// and time, the rows of a replicate together and in the order of the times.
    ///
    /// Args:
    ///     source: The text, or the path of its file: a `str` of more than one line is
    ///         the text, every other `str` and every `os.PathLike` is a path.
    ///
    /// Returns:
    ///     The sample.
    ///
    /// Raises:
    ///     ValueError: For a text of another header, a row which is no numbers, or
    ///         replicates of different times.
    ///     OSError: If the file cannot be read.
    #[staticmethod]
    fn from_csv(source: &Bound<'_, PyAny>) -> PyResult<Self> {
        let text = match source.cast::<PyString>() {
            Ok(text) if text.to_str()?.contains('\n') => text.to_str()?.to_string(),
            _ => read_file(&source.extract::<PathBuf>()?)?,
        };
        let inner = source
            .py()
            .detach(|| Sample::from_csv(&text))
            .map_err(analysis_error)?;
        Ok(Self { inner })
    }

    /// The sample as comma separated values, which `from_csv` reads.
    ///
    /// Args:
    ///     path: The file to write. Without, the text is returned.
    ///
    /// Returns:
    ///     The text, or `None` if it was written to `path`.
    ///
    /// Raises:
    ///     OSError: If the file cannot be written.
    #[pyo3(signature = (path=None))]
    fn to_csv(&self, py: Python<'_>, path: Option<PathBuf>) -> PyResult<Option<String>> {
        let text = detached(py, || self.inner.to_csv());
        match path {
            Some(path) => write_file(&path, &text).map(|()| None),
            None => Ok(Some(text)),
        }
    }

    /// Appends replicates.
    ///
    /// Args:
    ///     values: The values, of the shape (replicates, times, variables).
    ///
    /// Raises:
    ///     ValueError: If the shape does not fit the sample, or a value is not finite.
    fn push(&mut self, values: Values3<'_>) -> PyResult<()> {
        let values = replicate_values(&values, &self.inner)?;
        self.inner.push(&values).map_err(analysis_error)
    }

    /// The values of the sample.
    ///
    /// Returns:
    ///     A new array of the shape (replicates, times, variables).
    fn values<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray3<f64>> {
        let sample = &self.inner;
        let mut values = Vec::with_capacity(sample.size() * sample.n_cells());
        for replicate in 0..sample.size() {
            values.extend(sample.cells().iter().map(|cell| cell[replicate]));
        }
        replicates_array(py, values, sample.times().len(), sample.variables().len())
    }

    /// The sample of the replicates from `start` up to `stop`.
    ///
    /// Args:
    ///     start: The index of the first replicate.
    ///     stop: The index after the last replicate.
    ///
    /// Returns:
    ///     A new sample.
    ///
    /// Raises:
    ///     ValueError: If the replicates are not ones of the sample.
    fn subsample(&self, start: usize, stop: usize) -> PyResult<Self> {
        if start > stop || stop > self.inner.size() {
            return Err(PyValueError::new_err(format!(
                "the replicates {start} to {stop} of a sample of {}",
                self.inner.size()
            )));
        }
        Ok(Self {
            inner: self.inner.subsample(start..stop),
        })
    }

    /// Rounds every value to significant figures, in place.
    ///
    /// Samples of two simulators are compared at the precision of the coarser one.
    ///
    /// Args:
    ///     sig_figs: The number of significant figures.
    fn round(&mut self, sig_figs: u32) {
        self.inner.round(sig_figs);
    }

    /// The number of replicates.
    #[getter]
    fn size(&self) -> usize {
        self.inner.size()
    }

    /// The names of the variables.
    #[getter]
    fn variables(&self) -> Vec<String> {
        self.inner.variables().to_vec()
    }

    /// The simulation times, of the shape (times,).
    #[getter]
    fn times<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, self.inner.times())
    }

    fn __len__(&self) -> usize {
        self.inner.size()
    }

    fn __repr__(&self) -> String {
        format!(
            "Sample(size={}, times={}, variables={})",
            self.inner.size(),
            self.inner.times().len(),
            names(self.inner.variables())
        )
    }
}

/// The evaluations of the EFECT error of a test for reproducibility.
#[pyclass(name = "ErrorSample", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
struct PyErrorSample {
    inner: ErrorSample,
}

#[pymethods]
impl PyErrorSample {
    /// The size of the sample which was tested.
    #[getter]
    fn size(&self) -> usize {
        self.inner.size
    }

    /// The evaluations in the order they were drawn, of the shape (evaluations,).
    #[getter]
    fn errors<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.errors)
    }

    /// The mean of the evaluations.
    #[getter]
    fn mean(&self) -> f64 {
        self.inner.mean
    }

    /// The standard deviation of the evaluations (of the population, as a report states it).
    #[getter]
    fn stdev(&self) -> f64 {
        self.inner.stdev
    }

    /// The standard deviation of the evaluations as an estimate from a sample.
    ///
    /// It has the divisor `n - 1`, and the test of a curator uses it.
    #[getter]
    fn sample_stdev(&self) -> f64 {
        self.inner.sample_stdev()
    }

    /// The relative change of the mean with the last increment of evaluations.
    #[getter]
    fn change(&self) -> f64 {
        self.inner.change
    }

    /// Whether the mean converged before the largest number of evaluations.
    #[getter]
    fn converged(&self) -> bool {
        self.inner.converged
    }

    fn __len__(&self) -> usize {
        self.inner.errors.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "ErrorSample(size={}, evaluations={}, mean={:?}, stdev={:?}, converged={})",
            self.inner.size,
            self.inner.errors.len(),
            self.inner.mean,
            self.inner.stdev,
            truth(self.inner.converged)
        )
    }
}

/// An EFECT report: the data a modeler publishes with a model.
///
/// With a report others test whether they reproduce the stochastic results of the model.
/// Its JSON is the one of libSSR, so a report of either tool is read by the other.
///
/// Args:
///     variable_names: The names of the variables.
///     simulation_times: The simulation times, of the shape (times,).
///     sample_size: The size of the reported sample.
///     ecf_evals: The ECF evaluations, of the shape (times, variables, evaluations, 2)
///         with the real and the imaginary part last.
///     ecf_tval: The final values of the transform variable, of the shape
///         (times, variables).
///     error_metric_mean: The mean of the EFECT error of the test for reproducibility.
///     error_metric_stdev: The standard deviation of the EFECT error of the test for
///         reproducibility.
///     sig_figs: The significant figures of the results.
///     level: The EFECT level.
///     version: The EFECT version.
///
/// Raises:
///     ValueError: If the report is not complete and consistent.
#[pyclass(name = "EfectReport", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
struct PyEfectReport {
    inner: EfectReport,
}

#[pymethods]
impl PyEfectReport {
    #[new]
    #[pyo3(signature = (
        variable_names,
        simulation_times,
        sample_size,
        ecf_evals,
        ecf_tval,
        error_metric_mean,
        error_metric_stdev,
        sig_figs,
        *,
        level=efect_core::EFECT_LEVEL,
        version=efect_core::EFECT_VERSION,
    ))]
    #[expect(clippy::too_many_arguments, reason = "the fields of a report")]
    fn new(
        variable_names: Vec<String>,
        simulation_times: Values1<'_>,
        sample_size: usize,
        ecf_evals: Values4<'_>,
        ecf_tval: Values2<'_>,
        error_metric_mean: f64,
        error_metric_stdev: f64,
        sig_figs: u32,
        level: u32,
        version: u32,
    ) -> PyResult<Self> {
        let evaluations = ecf_evals.as_array();
        let finals = ecf_tval.as_array();
        let simulation_times: Vec<f64> = simulation_times.as_array().iter().copied().collect();
        let (times, variables) = (simulation_times.len(), variable_names.len());
        let (.., ecf_nval, parts) = evaluations.dim();
        if evaluations.dim() != (times, variables, ecf_nval, 2) || parts != 2 {
            return Err(PyValueError::new_err(format!(
                "ECF evaluations of the shape {:?} for {times} times and {variables} \
                 variables: the shape is (times, variables, evaluations, 2)",
                evaluations.shape()
            )));
        }
        if finals.dim() != (times, variables) {
            return Err(PyValueError::new_err(format!(
                "final transform variable values of the shape {:?} for {times} times and \
                 {variables} variables: the shape is (times, variables)",
                finals.shape()
            )));
        }
        let inner = EfectReport {
            level,
            version,
            variable_names,
            simulation_times,
            sample_size,
            ecf_nval,
            ecf_evals: evaluations.iter().copied().collect(),
            ecf_tval: finals.iter().copied().collect(),
            error_metric_mean,
            error_metric_stdev,
            sig_figs,
        };
        inner.validate().map_err(analysis_error)?;
        Ok(Self { inner })
    }

    /// The report of a sample.
    ///
    /// The sample is the reported one: a modeler reports the first half of the sample
    /// which passed the test for reproducibility, with the mean and the standard
    /// deviation of the EFECT error of that test. `modeler` does both.
    ///
    /// Args:
    ///     sample: The reported sample.
    ///     error_metric_mean: The mean of the EFECT error of the test for
    ///         reproducibility.
    ///     error_metric_stdev: The standard deviation of the EFECT error of the test for
    ///         reproducibility.
    ///     count: The number of evaluations of every ECF.
    ///     periods: The number of periods of the domain of every ECF.
    ///     sig_figs: The significant figures of the results.
    ///
    /// Returns:
    ///     The report with the ECF of every variable at every time.
    ///
    /// Raises:
    ///     ValueError: For an empty sample or values which are no report.
    #[staticmethod]
    #[pyo3(signature = (
        sample,
        *,
        error_metric_mean,
        error_metric_stdev,
        count=100,
        periods=5.0,
        sig_figs=6,
    ))]
    fn from_sample(
        py: Python<'_>,
        sample: &PySample,
        error_metric_mean: f64,
        error_metric_stdev: f64,
        count: usize,
        periods: f64,
        sig_figs: u32,
    ) -> PyResult<Self> {
        let options = ecf_options(count, periods)?;
        let sample = &sample.inner;
        detached(py, || {
            EfectReport::new(
                sample,
                &options,
                error_metric_mean,
                error_metric_stdev,
                sig_figs,
            )
        })
        .map(|inner| Self { inner })
        .map_err(analysis_error)
    }

    /// Reads the JSON text of a report.
    ///
    /// Args:
    ///     text: The JSON text, as `to_json` or libSSR writes it.
    ///
    /// Returns:
    ///     The report.
    ///
    /// Raises:
    ///     ValueError: For a text which is no JSON of a complete and consistent report.
    #[staticmethod]
    fn from_json(py: Python<'_>, text: &str) -> PyResult<Self> {
        detached(py, || EfectReport::from_json(text))
            .map(|inner| Self { inner })
            .map_err(analysis_error)
    }

    /// The JSON text of the report, in the form of libSSR.
    ///
    /// Returns:
    ///     The JSON text. Its doubles are read back to the bit.
    fn to_json(&self, py: Python<'_>) -> String {
        detached(py, || self.inner.to_json())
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
    fn read(py: Python<'_>, path: PathBuf) -> PyResult<Self> {
        Self::from_json(py, &read_file(&path)?)
    }

    /// Writes the JSON file of the report.
    ///
    /// Args:
    ///     path: The file.
    ///
    /// Raises:
    ///     OSError: If the file cannot be written.
    fn write(&self, py: Python<'_>, path: PathBuf) -> PyResult<()> {
        write_file(&path, &self.to_json(py))
    }

    /// The EFECT level.
    #[getter]
    fn level(&self) -> u32 {
        self.inner.level
    }

    /// The EFECT version.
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

    /// The size of the reported sample.
    ///
    /// It is half the size of the sample which passed the test for reproducibility.
    #[getter]
    fn sample_size(&self) -> usize {
        self.inner.sample_size
    }

    /// The number of evaluations of every ECF.
    #[getter]
    fn ecf_nval(&self) -> usize {
        self.inner.ecf_nval
    }

    /// The ECF evaluations.
    ///
    /// They have the shape (times, variables, evaluations, 2) with the real and the
    /// imaginary part last.
    #[getter]
    fn ecf_evals<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray4<f64>> {
        let report = &self.inner;
        let shape = (
            report.simulation_times.len(),
            report.variable_names.len(),
            report.ecf_nval,
            2,
        );
        Array4::from_shape_vec(shape, report.ecf_evals.clone())
            .expect("the ECF evaluations of a valid report")
            .into_pyarray(py)
    }

    /// The final values of the transform variable, of the shape (times, variables).
    #[getter]
    fn ecf_tval<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f64>> {
        let report = &self.inner;
        let shape = (report.simulation_times.len(), report.variable_names.len());
        Array2::from_shape_vec(shape, report.ecf_tval.clone())
            .expect("the final values of a valid report")
            .into_pyarray(py)
    }

    /// The mean of the EFECT error of the test for reproducibility.
    #[getter]
    fn error_metric_mean(&self) -> f64 {
        self.inner.error_metric_mean
    }

    /// The standard deviation of the EFECT error of the test for reproducibility.
    #[getter]
    fn error_metric_stdev(&self) -> f64 {
        self.inner.error_metric_stdev
    }

    /// The significant figures of the results.
    #[getter]
    fn sig_figs(&self) -> u32 {
        self.inner.sig_figs
    }

    fn __repr__(&self) -> String {
        format!(
            "EfectReport(sample_size={}, times={}, variables={}, error_metric_mean={:?}, \
             error_metric_stdev={:?})",
            self.inner.sample_size,
            self.inner.simulation_times.len(),
            names(&self.inner.variable_names),
            self.inner.error_metric_mean,
            self.inner.error_metric_stdev
        )
    }
}

/// The result of the test of a curator.
#[pyclass(name = "Comparison", module = "efect", frozen)]
struct PyComparison {
    inner: efect_core::Comparison,
}

#[pymethods]
impl PyComparison {
    /// The EFECT error of the curator's half and the report.
    #[getter]
    fn error(&self) -> f64 {
        self.inner.error
    }

    /// The time of the largest distance of the ECFs.
    #[getter]
    fn time(&self) -> f64 {
        self.inner.time
    }

    /// The variable of the largest distance of the ECFs.
    #[getter]
    fn variable(&self) -> &str {
        &self.inner.variable
    }

    /// The largest distance of the ECFs of every variable.
    ///
    /// They are in the order of the report and have the shape (variables,).
    #[getter]
    fn variable_errors<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, &self.inner.variable_errors)
    }

    /// The probability of the error.
    ///
    /// It is the probability that the error is drawn from the distribution of the
    /// curator's test for reproducibility.
    #[getter]
    fn p_value(&self) -> f64 {
        self.inner.p_value
    }

    /// The significance level.
    #[getter]
    fn alpha(&self) -> f64 {
        self.inner.alpha
    }

    /// Whether the report is reproduced: the probability is not below the level.
    #[getter]
    fn reproduced(&self) -> bool {
        self.inner.reproduced
    }

    /// The curator's test for reproducibility.
    #[getter]
    fn reproducibility(&self) -> PyErrorSample {
        PyErrorSample {
            inner: self.inner.reproducibility.clone(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Comparison(error={:?}, p_value={:?}, reproduced={}, variable='{}', time={:?})",
            self.inner.error,
            self.inner.p_value,
            truth(self.inner.reproduced),
            self.inner.variable,
            self.inner.time
        )
    }
}

/// The test for reproducibility of one size of the sample in the workflow of a modeler.
#[pyclass(name = "SizeTest", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
struct PySizeTest {
    inner: SizeTest,
}

#[pymethods]
impl PySizeTest {
    /// The size of the sample.
    #[getter]
    fn size(&self) -> usize {
        self.inner.size
    }

    /// The mean of the EFECT error.
    #[getter]
    fn mean(&self) -> f64 {
        self.inner.mean
    }

    /// The standard deviation of the EFECT error.
    #[getter]
    fn stdev(&self) -> f64 {
        self.inner.stdev
    }

    /// The number of evaluations of the EFECT error.
    #[getter]
    fn evaluations(&self) -> usize {
        self.inner.evaluations
    }

    /// The statistic of the convergence point: the mean plus the standard deviations.
    #[getter]
    fn statistic(&self) -> f64 {
        self.inner.statistic
    }

    /// Whether the size is accepted: the statistic is below the threshold.
    #[getter]
    fn accepted(&self) -> bool {
        self.inner.accepted
    }

    fn __repr__(&self) -> String {
        format!(
            "SizeTest(size={}, mean={:?}, stdev={:?}, statistic={:?}, accepted={})",
            self.inner.size,
            self.inner.mean,
            self.inner.stdev,
            self.inner.statistic,
            truth(self.inner.accepted)
        )
    }
}

/// A power law `a * n**b` of the EFECT error over the size `n` of a sample.
#[pyclass(name = "PowerLaw", module = "efect", frozen, eq)]
#[derive(Clone, PartialEq)]
struct PyPowerLaw {
    inner: PowerLaw,
}

#[pymethods]
impl PyPowerLaw {
    /// The factor.
    #[getter]
    fn a(&self) -> f64 {
        self.inner.a
    }

    /// The exponent.
    #[getter]
    fn b(&self) -> f64 {
        self.inner.b
    }

    /// The value at a size.
    ///
    /// Args:
    ///     n: The size of the sample.
    ///
    /// Returns:
    ///     The value `a * n**b`.
    fn at(&self, n: f64) -> f64 {
        self.inner.at(n)
    }

    /// The size at which the law reaches a value.
    ///
    /// Args:
    ///     y: The value, e.g. the threshold of the convergence point.
    ///
    /// Returns:
    ///     The size, or `None` for a law which does not decrease.
    fn size_for(&self, y: f64) -> Option<f64> {
        self.inner.size_for(y)
    }

    fn __repr__(&self) -> String {
        format!("PowerLaw(a={:?}, b={:?})", self.inner.a, self.inner.b)
    }
}

/// The outcome of the workflow of a modeler.
#[pyclass(name = "ModelerOutcome", module = "efect", frozen)]
struct PyModelerOutcome {
    tests: Vec<Py<PySizeTest>>,
    accepted: bool,
    report: Py<PyEfectReport>,
    sample: Py<PySample>,
    errors: Py<PyErrorSample>,
    power_law: Option<Py<PyPowerLaw>>,
}

#[pymethods]
impl PyModelerOutcome {
    /// The tests of the sizes, in their order.
    #[getter]
    fn tests(&self, py: Python<'_>) -> Vec<Py<PySizeTest>> {
        self.tests.iter().map(|test| test.clone_ref(py)).collect()
    }

    /// Whether the last size was accepted: the sample is reproducible.
    #[getter]
    fn accepted(&self) -> bool {
        self.accepted
    }

    /// The report of the last size.
    ///
    /// It is the report of the accepted sample, or of the largest one when no size was
    /// accepted: its statistics tell how far it is from reproducible.
    #[getter]
    fn report(&self, py: Python<'_>) -> Py<PyEfectReport> {
        self.report.clone_ref(py)
    }

    /// The sample of the last size, rounded to the significant figures.
    ///
    /// The report holds the ECFs of its first half.
    #[getter]
    fn sample(&self, py: Python<'_>) -> Py<PySample> {
        self.sample.clone_ref(py)
    }

    /// The evaluations of the EFECT error of the last size.
    #[getter]
    fn errors(&self, py: Python<'_>) -> Py<PyErrorSample> {
        self.errors.clone_ref(py)
    }

    /// The power law of the statistic over the sizes.
    ///
    /// Of the schedule `"pilot"` it is the law `n**-0.5` through the last test. Of the
    /// schedule `"doubling"` it is the fit of the sizes tested, with three sizes at least.
    #[getter]
    fn power_law(&self, py: Python<'_>) -> Option<Py<PyPowerLaw>> {
        self.power_law.as_ref().map(|law| law.clone_ref(py))
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        format!(
            "ModelerOutcome(accepted={}, size={}, tests={})",
            truth(self.accepted),
            self.sample.borrow(py).inner.size(),
            self.tests.len()
        )
    }
}

/// A simulator of the replicates of an SBML model, on sbmlsim-core.
///
/// The model is compiled once and its replicates are simulated in parallel. The
/// replicate of an index has the same values in every call, whatever the number of
/// threads and the replicates simulated before it. The replicates differ by the firings
/// of the stochastic simulation of Gillespie, by the draws of the distributions of the
/// initial assignments of the model (the package distrib of SBML), or by both.
///
/// Args:
///     sbml: The SBML model: its text, or the path of its file. A `str` which starts
///         with `<` is the text, every other `str` and every `os.PathLike` is a path.
///     times: The simulation times, ascending from the time 0 on, at which the model
///         starts.
///     method: `"gillespie"` for the stochastic simulation algorithm of Gillespie, or
///         `"deterministic"` for the deterministic integration of a model whose initial
///         assignments draw from distributions.
///     variables: The variables: the id of a species for its amount and `[id]` for its
///         concentration. Without, every species which reactions or rules change, as
///         amounts.
///     seed: The seed of the replicates.
///     threads: The number of threads of the simulations. Without, the threads of
///         `set_threads`, which are every CPU by default.
///     values: Values set before the initialization of the model, by id.
///     negative_propensity: What a negative kinetic law does with the method of
///         Gillespie: `"error"` fails the replicate, `"reverse"` fires the reaction in
///         its reverse direction with the absolute value of the law as its propensity.
///         `"reverse"` runs a model which writes a reversible reaction as one net rate.
///         It simulates the process of that net rate, which is the one of the two
///         directions only where one of them vanishes: where the law is forward minus
///         backward mass action the firings which cancel are left out, so the noise is
///         smaller. A curator uses the setting of the modeler. The deterministic method
///         ignores it.
///     system_size: The system size of the method of Gillespie: the number of particles
///         which one unit of the amounts of the model stands for, a positive and finite
///         number. It runs a model of rate equations, whose amounts are on the scale of
///         concentrations, as a model of particles: an amount `x` of the model is
///         `system_size * x` particles, the propensity of a reaction is `system_size`
///         times its kinetic law, and a firing changes an amount by the stoichiometry
///         over `system_size`. Every value stays in the units of the model. The initial
///         amounts must be whole numbers of particles. The simulation is the exact one
///         of the particles for kinetic laws of the order 0 and 1, and differs from it
///         by terms of the order `1 / system_size` for laws of a higher order. Without,
///         the amounts of the model are the particles. A curator uses the setting of
///         the modeler. The deterministic method ignores it.
///
/// Raises:
///     ValueError: If the setup is not usable, the model does not compile or the engine
///         refuses the simulation, e.g. the method of Gillespie for a model with a rate
///         rule.
///     OSError: If the file of the model cannot be read.
#[pyclass(name = "Simulator", module = "efect", frozen)]
struct PySimulator {
    inner: Simulator,
}

impl PySimulator {
    /// Simulates the replicates from `start` up to `stop` with the interpreter detached,
    /// and hands the values of every chunk to `take`.
    fn simulate(
        &self,
        py: Python<'_>,
        start: u64,
        stop: u64,
        take: &mut dyn FnMut(Vec<f64>) -> PyResult<()>,
    ) -> PyResult<()> {
        let mut from = start;
        while from < stop {
            py.check_signals()?;
            let to = (from + CHUNK).min(stop);
            let values = py
                .detach(|| self.inner.replicates(from..to))
                .map_err(simulator_error)?;
            take(values)?;
            from = to;
        }
        Ok(())
    }
}

#[pymethods]
impl PySimulator {
    #[new]
    #[pyo3(signature = (
        sbml,
        *,
        times,
        method="gillespie",
        variables=None,
        seed=0,
        threads=None,
        values=None,
        negative_propensity="error",
        system_size=None,
    ))]
    #[expect(clippy::too_many_arguments, reason = "the setup as keywords")]
    fn new(
        sbml: &Bound<'_, PyAny>,
        times: Values1<'_>,
        method: &str,
        variables: Option<Vec<String>>,
        seed: u64,
        threads: Option<usize>,
        values: Option<&Bound<'_, PyDict>>,
        negative_propensity: &str,
        system_size: Option<f64>,
    ) -> PyResult<Self> {
        let text = match sbml.cast::<PyString>() {
            Ok(text) if text.to_str()?.trim_start().starts_with('<') => text.to_str()?.to_string(),
            _ => read_file(&sbml.extract::<PathBuf>()?)?,
        };
        let method = match method {
            "gillespie" => Method::Gillespie,
            "deterministic" => Method::Deterministic,
            other => {
                return Err(PyValueError::new_err(format!(
                    "the method {other:?} is neither \"gillespie\" nor \"deterministic\""
                )));
            }
        };
        let negative_propensity = match negative_propensity {
            "error" => NegativePropensity::Error,
            "reverse" => NegativePropensity::Reverse,
            other => {
                return Err(PyValueError::new_err(format!(
                    "the negative propensity {other:?} is neither \"error\" nor \"reverse\""
                )));
            }
        };
        let values = match values {
            Some(values) => values
                .iter()
                .map(|(id, value)| Ok((id.extract::<String>()?, value.extract::<f64>()?)))
                .collect::<PyResult<Vec<_>>>()?,
            None => Vec::new(),
        };
        let setup = Setup {
            method,
            variables: variables.unwrap_or_default(),
            times: times.as_array().iter().copied().collect(),
            seed,
            // the threads of the package where the simulator names none
            threads: threads.or_else(|| pool().map(|pool| pool.current_num_threads())),
            values,
            negative_propensity,
            system_size,
        };
        sbml.py()
            .detach(|| Simulator::new(&text, &setup))
            .map(|inner| Self { inner })
            .map_err(simulator_error)
    }

    /// Simulates replicates.
    ///
    /// Args:
    ///     start: The index of the first replicate.
    ///     stop: The index after the last replicate.
    ///
    /// Returns:
    ///     The values of the replicates `start` up to `stop`, of the shape
    ///     (stop - start, times, variables).
    ///
    /// Raises:
    ///     ValueError: If `stop` is below `start`.
    ///     RuntimeError: With the first replicate which fails.
    fn replicates<'py>(
        &self,
        py: Python<'py>,
        start: u64,
        stop: u64,
    ) -> PyResult<Bound<'py, PyArray3<f64>>> {
        if stop < start {
            return Err(PyValueError::new_err(format!(
                "the replicates {start} to {stop}"
            )));
        }
        let (times, variables) = (self.inner.times().len(), self.inner.variables().len());
        let mut all = Vec::new();
        self.simulate(py, start, stop, &mut |values| {
            all.extend(values);
            Ok(())
        })?;
        Ok(replicates_array(py, all, times, variables))
    }

    /// Simulates the sample of the first replicates.
    ///
    /// Args:
    ///     size: The number of replicates.
    ///
    /// Returns:
    ///     The sample of the replicates 0 up to `size`.
    ///
    /// Raises:
    ///     RuntimeError: With the first replicate which fails.
    fn sample(&self, py: Python<'_>, size: u64) -> PyResult<PySample> {
        let mut sample = self.inner.sample();
        self.simulate(py, 0, size, &mut |values| {
            sample.push(&values).map_err(analysis_error)
        })?;
        Ok(PySample { inner: sample })
    }

    /// The variables of the replicates.
    #[getter]
    fn variables(&self) -> Vec<String> {
        self.inner.variables().to_vec()
    }

    /// The simulation times of the replicates, of the shape (times,).
    #[getter]
    fn times<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f64>> {
        PyArray1::from_slice(py, self.inner.times())
    }

    /// The work and the time of the simulations so far, measured around them.
    ///
    /// The keys are `threads`, `compile_seconds` (the model: loaded, compiled and
    /// prepared), `replicates`, `values` (one per replicate, time and variable),
    /// `simulation_seconds`, `replicates_per_second`, and `firings` and
    /// `firings_per_second` of the reactions with the method of Gillespie. A rate is
    /// `None` before a simulation, the firings are `None` for the deterministic method.
    #[getter]
    fn throughput<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let throughput = self.inner.throughput();
        let dict = PyDict::new(py);
        dict.set_item("threads", throughput.threads)?;
        dict.set_item("compile_seconds", throughput.compile_seconds)?;
        dict.set_item("replicates", throughput.replicates)?;
        dict.set_item("values", throughput.values)?;
        dict.set_item("simulation_seconds", throughput.simulation_seconds)?;
        dict.set_item("replicates_per_second", throughput.replicates_per_second())?;
        dict.set_item("firings", throughput.firings)?;
        dict.set_item("firings_per_second", throughput.firings_per_second())?;
        Ok(dict)
    }

    fn __repr__(&self) -> String {
        format!(
            "Simulator(times={}, variables={})",
            self.inner.times().len(),
            names(self.inner.variables())
        )
    }
}

/// The final value of the transform variable of the ECF of values.
///
/// The ECF of values of the standard deviation `sigma` is evaluated up to
/// `2 pi periods / sigma`, and up to 1 for values without variance.
///
/// Args:
///     values: The values of a variable at a time, of the shape (replicates,).
///     periods: The number of periods of the domain.
///
/// Returns:
///     The final value of the transform variable.
///
/// Raises:
///     ValueError: Without values, or for a value which is not finite.
#[pyfunction]
#[pyo3(signature = (values, periods=5.0))]
fn final_value(values: Values1<'_>, periods: f64) -> PyResult<f64> {
    let options = ecf_options(1, periods)?;
    let (_, stdev) = ecf::mean_stdev(&cell_values(&values)?);
    Ok(ecf::final_value(stdev, options.periods))
}

/// The empirical characteristic function (ECF) of values.
///
/// The ECF of the values `x_1, ..., x_n` at the transform variable `tau` is the mean of
/// `exp(i x_j tau)`. It is evaluated at `count` evenly spaced values of `tau` from 0 to
/// the final value.
///
/// Args:
///     values: The values of a variable at a time, of the shape (replicates,).
///     final_value: The final value of the transform variable. Without, the one of
///         `final_value(values, periods)`.
///     count: The number of evaluations.
///     periods: The number of periods of the domain, for the final value.
///
/// Returns:
///     The evaluations, of the shape (count, 2): the real and the imaginary part of
///     each, as libSSR gives them.
///
/// Raises:
///     ValueError: Without values or evaluations, or for a value which is not finite.
#[pyfunction(name = "ecf")]
#[pyo3(signature = (values, final_value=None, count=100, periods=5.0))]
fn ecf_of<'py>(
    py: Python<'py>,
    values: Values1<'py>,
    final_value: Option<f64>,
    count: usize,
    periods: f64,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let options = ecf_options(count, periods)?;
    let values = cell_values(&values)?;
    if final_value.is_some_and(|last| !last.is_finite()) {
        return Err(PyValueError::new_err(
            "the final value of the transform variable is not finite",
        ));
    }
    let evaluations = detached(py, || {
        let last = final_value
            .unwrap_or_else(|| ecf::final_value(ecf::mean_stdev(&values).1, options.periods));
        ecf::ecf(&values, last, options.count)
    });
    Ok(Array2::from_shape_vec((count, 2), evaluations)
        .expect("two parts of every evaluation")
        .into_pyarray(py))
}

/// The error of two ECFs of the same evaluations: their largest distance.
///
/// Args:
///     a: The evaluations of an ECF, of the shape (count, 2).
///     b: The evaluations of the other ECF, of the same shape.
///
/// Returns:
///     The largest distance of an evaluation of `a` and the one of `b`: 0 for equal
///     ECFs and at most 2.
///
/// Raises:
///     ValueError: If the shapes are not the same (count, 2).
#[pyfunction]
fn ecf_compare(a: Values2<'_>, b: Values2<'_>) -> PyResult<f64> {
    let (a, b) = (a.as_array(), b.as_array());
    if a.dim() != b.dim() || a.dim().1 != 2 {
        return Err(PyValueError::new_err(format!(
            "ECFs of the shapes {:?} and {:?}: both have the shape (count, 2)",
            a.shape(),
            b.shape()
        )));
    }
    let a: Vec<f64> = a.iter().copied().collect();
    let b: Vec<f64> = b.iter().copied().collect();
    Ok(ecf::compare(&a, &b))
}

/// The test for reproducibility: samples the EFECT error of a sample.
///
/// The sample is divided at random into two halves, and the EFECT error of the halves is
/// one evaluation: the largest distance of their ECFs over the transform variable, the
/// times and the variables. The evaluations are repeated with new halves until their
/// mean no longer changes.
///
/// Args:
///     sample: The sample, of two replicates at least.
///     count: The number of evaluations of every ECF, two at least.
///     periods: The number of periods of the domain of every ECF.
///     increment: The number of evaluations of the error between two checks of the
///         convergence.
///     tolerance: The relative change of the mean of the evaluations below which the
///         sampling ends.
///     max_evaluations: The largest number of evaluations.
///     seed: The seed of the halves.
///
/// Returns:
///     The evaluations of the EFECT error with their mean and standard deviation.
///
/// Raises:
///     ValueError: For a sample of fewer than two replicates, or options without
///         evaluations.
#[pyfunction]
#[pyo3(signature = (
    sample,
    *,
    count=100,
    periods=5.0,
    increment=100,
    tolerance=1e-3,
    max_evaluations=10_000,
    seed=0,
))]
#[expect(clippy::too_many_arguments, reason = "the options as keywords")]
fn test_reproducibility(
    py: Python<'_>,
    sample: &PySample,
    count: usize,
    periods: f64,
    increment: usize,
    tolerance: f64,
    max_evaluations: usize,
    seed: u64,
) -> PyResult<PyErrorSample> {
    let options = sampling_options(count, periods, increment, tolerance, max_evaluations, seed)?;
    let sample = &sample.inner;
    detached(py, || reproducibility::sample_error(sample, &options))
        .map(|inner| PyErrorSample { inner })
        .map_err(analysis_error)
}

/// The EFECT error of two samples of the same variables and times.
///
/// The error is the largest distance of the ECFs of the samples over the transform
/// variable, the times and the variables. The ECFs of a variable at a time are evaluated
/// on the domain of the standard deviation of its values in `reference`.
///
/// Args:
///     reference: The sample whose values give the domains of the ECFs.
///     other: The sample to compare with it.
///     count: The number of evaluations of every ECF.
///     periods: The number of periods of the domain of every ECF.
///
/// Returns:
///     The EFECT error: 0 for equal samples and at most 2.
///
/// Raises:
///     ValueError: If the samples differ in their variables or times, or one is empty.
#[pyfunction]
#[pyo3(signature = (reference, other, *, count=100, periods=5.0))]
fn efect_error(
    py: Python<'_>,
    reference: &PySample,
    other: &PySample,
    count: usize,
    periods: f64,
) -> PyResult<f64> {
    let options = ecf_options(count, periods)?;
    let (reference, other) = (&reference.inner, &other.inner);
    detached(py, || {
        reproducibility::error_of_samples(reference, other, &options)
    })
    .map_err(analysis_error)
}

/// The EFECT error of two halves of one sample: one evaluation of the test for reproducibility.
///
/// The ECFs of a variable at a time are evaluated for both halves on the domain of the
/// standard deviation of its values in the whole sample.
///
/// Args:
///     sample: The sample, of two replicates at least.
///     half: The indices of the replicates of one half, each once and in any order. The
///         other half is the rest of the sample.
///     count: The number of evaluations of every ECF, two at least.
///     periods: The number of periods of the domain of every ECF.
///
/// Returns:
///     The EFECT error of the halves.
///
/// Raises:
///     ValueError: If the half is no proper subset of the replicates, or the sample or
///         the options are not usable.
#[pyfunction]
#[pyo3(signature = (sample, half, *, count=100, periods=5.0))]
fn halves_error(
    py: Python<'_>,
    sample: &PySample,
    mut half: Vec<u32>,
    count: usize,
    periods: f64,
) -> PyResult<f64> {
    let options = ecf_options(count, periods)?;
    half.sort_unstable();
    let sample = &sample.inner;
    detached(py, || {
        reproducibility::error_of_halves(sample, &half, &options)
    })
    .map_err(analysis_error)
}

/// The probability that the error of a comparison is drawn from a distribution of errors.
///
/// The probability follows from the inequality of Chebyshev for an unknown mean and
/// variance (Saw et al. 1984). It is the `pvals` of libSSR.
///
/// Args:
///     mean: The mean of the evaluations of the distribution.
///     stdev: The standard deviation of the evaluations (of the sample, with the divisor
///         `n - 1`).
///     error: The error of the comparison.
///     n: The number of evaluations.
///
/// Returns:
///     The probability: 1 for an error below the mean.
#[pyfunction]
fn p_value(mean: f64, stdev: f64, error: f64, n: usize) -> f64 {
    efect_core::p_value(mean, stdev, error, n)
}

/// The test of a curator: whether an independent sample reproduces a report.
///
/// The test is the one of the report.
///
/// For an `EfectReport` the first `2 * report.sample_size` replicates of the sample are
/// rounded to the significant figures of the report and tested for reproducibility, then
/// a random half of them is compared with the report. The report is reproduced when the
/// probability that the EFECT error of this comparison is drawn from the distribution of
/// the EFECT error of the test is not below the significance level.
///
/// For a `KsReport` the first `report.sample_size` replicates are rounded and the
/// distribution function of every cell is compared with the reported one by the statistic
/// of Kolmogorov and Smirnov. For a `JointReport` the replicates are projected on the
/// directions of the report and the distribution functions of the projections are
/// compared. In both the exact p-values are adjusted by the procedure of Holm, and the
/// report is reproduced when no adjusted p-value is below the significance level.
///
/// Args:
///     report: The report of the modeler.
///     sample: The curator's sample, with the variables and the times of the report: of
///         twice the reported size at least for an `EfectReport`, of the reported size at
///         least for a `KsReport` or a `JointReport`.
///     alpha: The significance level.
///     periods: The number of periods of the domain of every ECF of the curator's test
///         for reproducibility. The number of evaluations is the one of the report. Of an
///         `EfectReport` only, as the four options which follow.
///     increment: The number of evaluations of the error between two checks of the
///         convergence.
///     tolerance: The relative change of the mean of the evaluations below which the
///         sampling ends.
///     max_evaluations: The largest number of evaluations.
///     seed: The seed of the halves.
///
/// Returns:
///     The result of the test of the report: a `Comparison`, a `KsComparison` or a
///     `JointComparison`, each with the p-value and the verdict `reproduced`.
///
/// Raises:
///     ValueError: If the sample has other variables or times than the report or is too
///         small.
///     TypeError: If the report is no report.
#[pyfunction]
#[pyo3(signature = (
    report,
    sample,
    *,
    alpha=0.05,
    periods=5.0,
    increment=100,
    tolerance=1e-3,
    max_evaluations=10_000,
    seed=0,
))]
#[expect(clippy::too_many_arguments, reason = "the options as keywords")]
fn compare(
    py: Python<'_>,
    report: &Bound<'_, PyAny>,
    sample: &PySample,
    alpha: f64,
    periods: f64,
    increment: usize,
    tolerance: f64,
    max_evaluations: usize,
    seed: u64,
) -> PyResult<Py<PyAny>> {
    let sample = &sample.inner;
    if let Ok(report) = report.cast::<distribution::PyKsReport>() {
        let report = &report.get().inner;
        let inner = detached(py, || efect_core::ks::compare(report, sample, alpha))
            .map_err(analysis_error)?;
        return Ok(Py::new(py, distribution::PyKsComparison { inner })?.into_any());
    }
    if let Ok(report) = report.cast::<distribution::PyJointReport>() {
        let report = &report.get().inner;
        let inner = detached(py, || efect_core::joint::compare(report, sample, alpha))
            .map_err(analysis_error)?;
        return Ok(Py::new(py, distribution::PyJointComparison { inner })?.into_any());
    }
    let Ok(report) = report.cast::<PyEfectReport>() else {
        return Err(PyTypeError::new_err(
            "the report is an EfectReport, a KsReport or a JointReport",
        ));
    };
    let report = &report.get().inner;
    let options = CuratorOptions {
        sampling: sampling_options(
            report.ecf_nval,
            periods,
            increment,
            tolerance,
            max_evaluations,
            seed,
        )?,
        alpha,
    };
    let inner =
        detached(py, || efect_core::compare(report, sample, &options)).map_err(analysis_error)?;
    Ok(Py::new(py, PyComparison { inner })?.into_any())
}

/// The source of the replicates of the workflow of a modeler.
enum Source<'a, 'py> {
    /// A simulator of this module, which simulates with the interpreter detached.
    Simulator(&'a PySimulator),
    /// A callable of Python: `(start, stop)` to the values of the replicates.
    Callable(&'a Bound<'py, PyAny>),
}

impl Source<'_, '_> {
    /// Appends the replicates up to `size` to `sample`.
    fn extend(&self, py: Python<'_>, sample: &mut Sample, size: usize) -> PyResult<()> {
        let from = sample.size();
        match self {
            Source::Simulator(simulator) => {
                simulator.simulate(py, from as u64, size as u64, &mut |values| {
                    sample.push(&values).map_err(analysis_error)
                })
            }
            Source::Callable(callable) => {
                let values = callable.call1((from, size))?;
                let values: Values3<'_> = values.extract().map_err(|_| {
                    PyTypeError::new_err(
                        "the source returns an array of the shape \
                         (stop - start, times, variables)",
                    )
                })?;
                let values = replicate_values(&values, sample)?;
                sample.push(&values).map_err(analysis_error)?;
                if sample.size() != size {
                    return Err(PyValueError::new_err(format!(
                        "{} replicates were asked of the source, {} were given",
                        size - from,
                        sample.size() - from
                    )));
                }
                Ok(())
            }
        }
    }
}

/// The workflow of a modeler: simulates a reproducible sample and writes its report.
///
/// `test` chooses how samples are compared.
///
/// With `"efect"` the sample is tested for reproducibility at increasing sizes. A size is
/// accepted at the EFECT convergence point: the mean of the EFECT error plus `deviations`
/// standard deviations is below `threshold`. The sizes follow `schedule`: `"pilot"` tests
/// a pilot sample of `pilot_size` replicates, predicts the size from the statistic of that
/// test, which falls as the inverse square root of the size, and confirms it with one
/// test; `"doubling"` doubles `initial_size` and then fits a power law to the sizes tested
/// so far. The report holds the ECFs of the first half of the last sample.
///
/// With `"ks"` the sample has the size at which two independent samples differ by at most
/// `ks_tolerance` in the distribution function of every cell with the probability
/// `1 - alpha` at least (`sample_size`), and the report holds the distribution function of
/// every cell. With `"joint"` the first `calibration` replicates give the mean and the
/// standard deviation of every cell, and the report holds the distribution functions of
/// the projections of the replicates after them on `directions` directions.
///
/// Args:
///     source: The source of the replicates: a `Simulator`, an `ExternalSimulator`,
///         or a callable `(start, stop)` which returns the values of the replicates
///         `start` up to `stop` of any simulator as an array of the shape
///         (stop - start, times, variables). A source gives the replicate of an index
///         the same values in every call.
///     variables: The names of the variables of a callable. Not with a simulator, which
///         has its own.
///     times: The simulation times of a callable. Not with a simulator, which has its
///         own.
///     sample: The first replicates of the source, if they exist already. The sample is
///         not changed.
///     test: `"efect"`, `"ks"` or `"joint"`.
///     threshold: The threshold of the EFECT convergence point.
///     deviations: The number of standard deviations of the EFECT convergence point.
///     schedule: `"pilot"` or `"doubling"`, of the test `"efect"`.
///     pilot_size: The size of the pilot sample of the schedule `"pilot"`, 4 at least.
///     margin: The factor of the size the schedule `"pilot"` predicts, 1 at least: the
///         scatter of the statistic between two tests.
///     initial_size: The first size of the sample of the schedule `"doubling"`, 4 at
///         least.
///     max_size: The largest size of the sample of the test `"efect"`.
///     growth: The factor of the next size of the schedule `"doubling"` while no power
///         law predicts one.
///     sig_figs: The significant figures the results are rounded to.
///     count: The number of evaluations of every ECF, two at least.
///     periods: The number of periods of the domain of every ECF.
///     increment: The number of evaluations of the error between two checks of the
///         convergence.
///     tolerance: The relative change of the mean of the evaluations below which the
///         sampling of a test ends.
///     max_evaluations: The largest number of evaluations of a test.
///     seed: The seed of the halves.
///     ks_tolerance: The tolerance of the tests `"ks"` and `"joint"`: the largest
///         difference of two distribution functions, a probability.
///     alpha: The level of the tests `"ks"` and `"joint"`: the probability with which
///         two samples of the model may differ by more than the tolerance.
///     knots: The largest number of values of a distribution function of a report; 0
///         stores every one exactly.
///     directions: The number of directions of the test `"joint"`.
///     calibration: The number of calibration replicates of the test `"joint"`.
///     projection_seed: The seed of the directions of the test `"joint"`.
///     progress: A callable which receives the `SizeTest` of every size after its test,
///         of the test `"efect"`.
///
/// Returns:
///     Of the test `"efect"` a `ModelerOutcome`: the tests of the sizes, the report and
///     the sample of the last size. Of the tests `"ks"` and `"joint"` a
///     `DistributionOutcome`: the report and the sample.
///
/// Raises:
///     ValueError: If the options are not usable, or the values of the source do not
///         fit.
///     TypeError: If the source is no simulator and no callable, a simulator comes
///         with variables or times, or a callable without them.
///     RuntimeError: If a replicate of a `Simulator` fails.
#[pyfunction]
#[pyo3(signature = (
    source,
    *,
    variables=None,
    times=None,
    sample=None,
    test="efect",
    threshold=0.075,
    deviations=3.0,
    schedule="pilot",
    pilot_size=1000,
    margin=efect_core::modeler::PILOT_MARGIN,
    initial_size=100,
    max_size=100_000,
    growth=2.0,
    sig_figs=6,
    count=100,
    periods=5.0,
    increment=100,
    tolerance=1e-3,
    max_evaluations=10_000,
    seed=0,
    ks_tolerance=0.05,
    alpha=0.05,
    knots=200,
    directions=64,
    calibration=1000,
    projection_seed=0,
    progress=None,
))]
#[expect(clippy::too_many_arguments, reason = "the options as keywords")]
fn modeler<'py>(
    py: Python<'py>,
    source: &Bound<'py, PyAny>,
    variables: Option<Vec<String>>,
    times: Option<Values1<'py>>,
    sample: Option<&PySample>,
    test: &str,
    threshold: f64,
    deviations: f64,
    schedule: &str,
    pilot_size: usize,
    margin: f64,
    initial_size: usize,
    max_size: usize,
    growth: f64,
    sig_figs: u32,
    count: usize,
    periods: f64,
    increment: usize,
    tolerance: f64,
    max_evaluations: usize,
    seed: u64,
    ks_tolerance: f64,
    alpha: f64,
    knots: usize,
    directions: usize,
    calibration: usize,
    projection_seed: u64,
    progress: Option<&Bound<'py, PyAny>>,
) -> PyResult<Py<PyAny>> {
    if !matches!(test, "efect" | "ks" | "joint") {
        return Err(PyValueError::new_err(format!(
            "the test {test} is not known: \"efect\", \"ks\" or \"joint\""
        )));
    }
    let options = ModelerOptions {
        sampling: sampling_options(count, periods, increment, tolerance, max_evaluations, seed)?,
        threshold,
        deviations,
        schedule: match schedule {
            "pilot" => Schedule::Pilot,
            "doubling" => Schedule::Doubling,
            other => {
                return Err(PyValueError::new_err(format!(
                    "the schedule {other} is not known: \"pilot\" or \"doubling\""
                )));
            }
        },
        pilot_size,
        margin,
        initial_size,
        growth,
        max_size,
        sig_figs,
    };
    let distribution = JointOptions {
        tolerance: ks_tolerance,
        alpha,
        knots,
        sig_figs,
        directions,
        calibration,
        seed: projection_seed,
    };
    let simulator = source.cast::<PySimulator>().ok();
    // the method `replicates` of an external simulator, which is its callable
    let replicates;
    let (source, empty) = match &simulator {
        Some(simulator) => {
            if variables.is_some() || times.is_some() {
                return Err(PyTypeError::new_err(
                    "a Simulator has its own variables and times",
                ));
            }
            let simulator = simulator.get();
            (Source::Simulator(simulator), simulator.inner.sample())
        }
        None => {
            let external = py.import("efect._external")?.getattr("ExternalSimulator")?;
            let (callable, variables, times) = if source.is_instance(&external)? {
                if variables.is_some() || times.is_some() {
                    return Err(PyTypeError::new_err(
                        "an ExternalSimulator has its own variables and times",
                    ));
                }
                replicates = source.getattr("replicates")?;
                let variables: Vec<String> = source.getattr("variables")?.extract()?;
                let times: Values1<'py> = source.getattr("times")?.extract()?;
                (&replicates, variables, times)
            } else {
                if !source.is_callable() {
                    return Err(PyTypeError::new_err(
                        "the source is a Simulator, an ExternalSimulator or a callable \
                         (start, stop)",
                    ));
                }
                let (Some(variables), Some(times)) = (variables, times) else {
                    return Err(PyTypeError::new_err(
                        "a callable source needs the variables and the times of its values",
                    ));
                };
                (source, variables, times)
            };
            let times = times.as_array().iter().copied().collect();
            let empty = Sample::new(variables, times).map_err(analysis_error)?;
            (Source::Callable(callable), empty)
        }
    };
    let mut grown = match sample {
        Some(sample) => {
            let sample = &sample.inner;
            if sample.variables() != empty.variables() || sample.times() != empty.times() {
                return Err(PyValueError::new_err(
                    "the sample has other variables or times than the source",
                ));
            }
            sample.clone()
        }
        None => empty,
    };

    if test != "efect" {
        return distribution_modeler(py, &source, grown, test == "ks", &distribution);
    }
    let mut modeler = Modeler::new(options).map_err(analysis_error)?;
    grown.round(sig_figs);
    while let Some(size) = modeler.next_size() {
        py.check_signals()?;
        let from = grown.size();
        if size > from {
            source.extend(py, &mut grown, size)?;
            grown.round_from(from, sig_figs);
        }
        let test = detached(py, || modeler.test(&grown).cloned()).map_err(analysis_error)?;
        if let Some(progress) = progress {
            progress.call1((PySizeTest { inner: test },))?;
        }
    }
    let report = detached(py, || modeler.report(&grown)).map_err(analysis_error)?;
    let errors = modeler.last_errors().cloned().expect("a tested size");
    let power_law = modeler
        .power_law()
        .map(|inner| Py::new(py, PyPowerLaw { inner }))
        .transpose()?;
    let outcome = PyModelerOutcome {
        accepted: modeler.accepted(),
        tests: modeler
            .tests()
            .iter()
            .map(|test| {
                Py::new(
                    py,
                    PySizeTest {
                        inner: test.clone(),
                    },
                )
            })
            .collect::<PyResult<_>>()?,
        report: Py::new(py, PyEfectReport { inner: report })?,
        sample: Py::new(py, PySample { inner: grown })?,
        errors: Py::new(py, PyErrorSample { inner: errors })?,
        power_law,
    };
    Ok(Py::new(py, outcome)?.into_any())
}

/// A source of Python as the source of the analysis, which keeps the exception of a
/// failure.
struct Replicates<'a, 'b, 'py> {
    py: Python<'py>,
    source: &'a Source<'b, 'py>,
    error: Option<PyErr>,
}

impl efect_core::Source for Replicates<'_, '_, '_> {
    fn extend(&mut self, sample: &mut Sample, count: usize) -> Result<(), efect_core::Error> {
        let size = sample.size() + count;
        self.py
            .check_signals()
            .and_then(|()| self.source.extend(self.py, sample, size))
            .map_err(|error| {
                let message = error.to_string();
                self.error = Some(error);
                efect_core::Error::Source(message)
            })
    }
}

/// The workflow of a modeler of the tests `ks` and `joint`.
fn distribution_modeler(
    py: Python<'_>,
    source: &Source<'_, '_>,
    mut grown: Sample,
    ks: bool,
    options: &JointOptions,
) -> PyResult<Py<PyAny>> {
    let mut replicates = Replicates {
        py,
        source,
        error: None,
    };
    let (report, consistent) = if ks {
        efect_core::ks::run(&mut replicates, &mut grown, &options.ks()).map(|inner| {
            let consistent = inner.halves.p_value >= inner.alpha;
            (
                Py::new(py, distribution::PyKsReport { inner }).map(Py::into_any),
                consistent,
            )
        })
    } else {
        efect_core::joint::run(&mut replicates, &mut grown, options).map(|inner| {
            let consistent = inner.halves.p_value >= inner.alpha;
            (
                Py::new(py, distribution::PyJointReport { inner }).map(Py::into_any),
                consistent,
            )
        })
    }
    .map_err(|error| {
        replicates
            .error
            .take()
            .unwrap_or_else(|| analysis_error(error))
    })?;
    let outcome = distribution::PyDistributionOutcome {
        report: report?,
        sample: Py::new(py, PySample { inner: grown })?,
        consistent,
    };
    Ok(Py::new(py, outcome)?.into_any())
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("EFECT_LEVEL", efect_core::EFECT_LEVEL)?;
    m.add("EFECT_VERSION", efect_core::EFECT_VERSION)?;
    m.add_class::<PySample>()?;
    m.add_class::<PyErrorSample>()?;
    m.add_class::<PyEfectReport>()?;
    m.add_class::<PyComparison>()?;
    m.add_class::<PySizeTest>()?;
    m.add_class::<PyPowerLaw>()?;
    m.add_class::<PyModelerOutcome>()?;
    m.add_class::<PySimulator>()?;
    m.add_function(wrap_pyfunction!(set_threads, m)?)?;
    m.add_function(wrap_pyfunction!(get_threads, m)?)?;
    m.add_function(wrap_pyfunction!(final_value, m)?)?;
    m.add_function(wrap_pyfunction!(ecf_of, m)?)?;
    m.add_function(wrap_pyfunction!(ecf_compare, m)?)?;
    m.add_function(wrap_pyfunction!(test_reproducibility, m)?)?;
    m.add_function(wrap_pyfunction!(efect_error, m)?)?;
    m.add_function(wrap_pyfunction!(halves_error, m)?)?;
    m.add_function(wrap_pyfunction!(p_value, m)?)?;
    m.add_function(wrap_pyfunction!(compare, m)?)?;
    m.add_function(wrap_pyfunction!(modeler, m)?)?;
    m.add_class::<distribution::PyEdf>()?;
    m.add_class::<distribution::PyKsReport>()?;
    m.add_class::<distribution::PyJointReport>()?;
    m.add_class::<distribution::PyKsComparison>()?;
    m.add_class::<distribution::PyJointComparison>()?;
    m.add_class::<distribution::PyDistributionOutcome>()?;
    m.add_function(wrap_pyfunction!(distribution::ks_statistic, m)?)?;
    m.add_function(wrap_pyfunction!(distribution::ks_p_value, m)?)?;
    m.add_function(wrap_pyfunction!(distribution::energy_distance, m)?)?;
    m.add_function(wrap_pyfunction!(distribution::holm, m)?)?;
    m.add_function(wrap_pyfunction!(distribution::sample_size, m)?)?;
    m.add_function(wrap_pyfunction!(distribution::compare_samples, m)?)?;
    m.add_function(wrap_pyfunction!(distribution::read_report, m)?)?;
    Ok(())
}
