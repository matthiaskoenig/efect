//! The efect module for a browser, `efect.wasm`.
//!
//! The module is built for `wasm32-unknown-unknown` and imports nothing: it reads no file,
//! opens no socket and draws no random bytes of a host. A page which loads it analyses the
//! results of stochastic simulations with no server behind it. The simulations themselves
//! are not part of the module: a page simulates with the WebAssembly engine of sbmlsim-core
//! in its own workers and hands the results over as numbers.
//!
//! The interface is the C ABI of three functions, so the module needs no binding generator:
//!
//! 1. `allocate(len)` gives a buffer of `len` bytes, aligned for doubles, which the caller
//!    writes a request and its numbers into,
//! 2. `call(request, request_len, data, data_len, out_len)` answers a request, the JSON of
//!    an operation ([`dispatch`]) with `data_len` doubles of data, writes the length of the
//!    answer through `out_len` and gives back a buffer of exactly that length: the JSON
//!    `{"ok": ...}` or `{"error": "..."}`,
//! 3. `deallocate(pointer, len)` gives a buffer back, the answer included.
//!
//! The samples and the workflows of a modeler live in the module, named by a handle, because
//! a sample is large and grows: a page pushes replicates as it simulates them and asks for
//! tests in between.
//!
//! A panic in a wasm module is a trap, and a trapped module is dead. Every failure is
//! therefore an answer.

use std::alloc::{Layout, alloc, dealloc};
use std::cell::RefCell;
use std::collections::BTreeMap;

use efect_core::curator::{self, Distance};
use efect_core::ecf;
use efect_core::modeler::Modeler;
use efect_core::{
    CuratorOptions, EcfOptions, EfectReport, ModelerOptions, Sample, Sampler, SamplingOptions,
    reproducibility,
};
use serde::Deserialize;
use serde_json::{Value, json};

/// The most bytes an input may carry, a gibibyte: a larger length is a mistake of the caller
/// and is refused before any slice exists.
const MAX_INPUT: usize = 1 << 30;

/// The state of the module: its samples and workflows by their handles.
#[derive(Default)]
struct State {
    next: u32,
    samples: BTreeMap<u32, Sample>,
    modelers: BTreeMap<u32, Modeler>,
    samplers: BTreeMap<u32, Sampler>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    /// The versions of the module.
    About,
    /// A new empty sample.
    SampleCreate {
        variables: Vec<String>,
        times: Vec<f64>,
    },
    /// Appends the replicates of the data to a sample, rounded to the significant figures
    /// when given.
    SamplePush { sample: u32, sig_figs: Option<u32> },
    /// A sample of comma separated values.
    SampleFromCsv { csv: String },
    /// A sample as comma separated values.
    SampleCsv { sample: u32 },
    /// The statistics of every cell of a sample: its mean, standard deviation and quantiles.
    SampleSummary {
        sample: u32,
        #[serde(default)]
        quantiles: Vec<f64>,
    },
    /// The values of the first replicates of a sample, for a plot of trajectories.
    SampleTrajectories { sample: u32, count: usize },
    /// Forgets a sample.
    SampleDrop { sample: u32 },
    /// The ECF of a cell of a sample, on the domain of its standard deviation or up to the
    /// final value given.
    Ecf {
        sample: u32,
        time: usize,
        variable: usize,
        #[serde(default)]
        options: EcfOptions,
        final_value: Option<f64>,
        /// The replicates the ECF is of, every one without.
        size: Option<usize>,
    },
    /// The test for reproducibility of a sample.
    Test {
        sample: u32,
        #[serde(default)]
        sampling: SamplingOptions,
    },
    /// A new workflow of a modeler.
    ModelerCreate {
        #[serde(default)]
        options: ModelerOptions,
    },
    /// The test of the next size of a workflow, of a sample of that size.
    ModelerTest { modeler: u32, sample: u32 },
    /// The report of the sample of the last test of a workflow.
    ModelerReport { modeler: u32, sample: u32 },
    /// Forgets a workflow.
    ModelerDrop { modeler: u32 },
    /// The test of a curator: whether a sample reproduces a report.
    Compare {
        report: Value,
        sample: u32,
        #[serde(default)]
        options: CuratorOptions,
    },
    /// Checks a report and gives its summary.
    ReportValidate { report: Value },

    // The operations below evaluate a sample in parts: samples of the same replicates with a
    // part of the times each, which the workers of a page hold. A coordinator combines them.
    /// The evaluations of one increment of the test for reproducibility of a sample or of a
    /// part of one. The evaluations of a sample are the largest ones of its parts.
    TestIncrement {
        sample: u32,
        #[serde(default)]
        sampling: SamplingOptions,
        increment: usize,
    },
    /// A new sampling of the test for reproducibility of a sample of `size` replicates.
    SamplerCreate {
        size: usize,
        #[serde(default)]
        sampling: SamplingOptions,
    },
    /// Takes the evaluations of the next increment, the data, into a sampling.
    SamplerPush { sampler: u32 },
    /// Ends a sampling and gives its evaluations.
    SamplerFinish { sampler: u32 },
    /// Ends a sampling and takes it as the test of the next size of a workflow.
    ModelerRecord { modeler: u32, sampler: u32 },
    /// The report of the first half of a sample or of a part of one, with the mean and the
    /// standard deviation of the EFECT error of its test.
    ReportOfSample {
        sample: u32,
        #[serde(default)]
        options: EcfOptions,
        error_mean: f64,
        error_stdev: f64,
        sig_figs: u32,
    },
    /// The part of a report at the times of the indices from `from` to before `to`.
    ReportPart {
        report: Value,
        from: usize,
        to: usize,
    },
    /// The report of its parts, in the order of their times.
    ReportMerge { reports: Vec<Value> },
    /// The sample of a curator as the test takes it, a new sample: the variables and times of
    /// a report or of a part of one.
    CuratorPrepare { report: Value, sample: u32 },
    /// The sampling of the test for reproducibility of a curator.
    CuratorSampling {
        report: Value,
        #[serde(default)]
        options: CuratorOptions,
    },
    /// The distance of a random half of a prepared sample to a report, or of their parts.
    CuratorDistance {
        report: Value,
        sample: u32,
        #[serde(default)]
        seed: u64,
    },
    /// The result of a curator from the distances of the parts and the sampling of the test
    /// for reproducibility, which ends.
    CuratorDecide {
        distances: Vec<Distance>,
        sampler: u32,
        #[serde(default = "alpha")]
        alpha: f64,
    },
}

fn alpha() -> f64 {
    CuratorOptions::default().alpha
}

fn sampler_state(sampler: &Sampler) -> Value {
    json!({
        "next": sampler.next(),
        "evaluations": sampler.evaluations(),
        "change": if sampler.change().is_finite() { json!(sampler.change()) } else { Value::Null },
    })
}

fn sample(state: &State, handle: u32) -> Result<&Sample, String> {
    state
        .samples
        .get(&handle)
        .ok_or_else(|| format!("no sample {handle}"))
}

fn modeler_state(modeler: &Modeler) -> Value {
    json!({
        "tests": modeler.tests(),
        "next_size": modeler.next_size(),
        "accepted": modeler.accepted(),
        "power_law": modeler.power_law(),
    })
}

/// The quantile `q` of ascending values, linearly interpolated.
fn quantile(sorted: &[f64], q: f64) -> f64 {
    let at = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let low = at.floor() as usize;
    let high = (low + 1).min(sorted.len() - 1);
    sorted[low] + (sorted[high] - sorted[low]) * (at - low as f64)
}

fn answer(state: &mut State, request: Request, data: &[f64]) -> Result<Value, String> {
    let text = |e: efect_core::Error| e.to_string();
    match request {
        Request::About => Ok(json!({
            "version": env!("CARGO_PKG_VERSION"),
            "efect_level": efect_core::EFECT_LEVEL,
            "efect_version": efect_core::EFECT_VERSION,
        })),
        Request::SampleCreate { variables, times } => {
            let sample = Sample::new(variables, times).map_err(text)?;
            state.next += 1;
            state.samples.insert(state.next, sample);
            Ok(json!({ "sample": state.next }))
        }
        Request::SamplePush { sample, sig_figs } => {
            let sample = state
                .samples
                .get_mut(&sample)
                .ok_or_else(|| format!("no sample {sample}"))?;
            let first = sample.size();
            sample.push(data).map_err(text)?;
            if let Some(sig_figs) = sig_figs {
                sample.round_from(first, sig_figs);
            }
            Ok(json!({ "size": sample.size() }))
        }
        Request::SampleFromCsv { csv } => {
            let sample = Sample::from_csv(&csv).map_err(text)?;
            let answer = json!({
                "sample": state.next + 1,
                "variables": sample.variables(),
                "times": sample.times(),
                "size": sample.size(),
            });
            state.next += 1;
            state.samples.insert(state.next, sample);
            Ok(answer)
        }
        Request::SampleCsv { sample: handle } => {
            Ok(json!({ "csv": sample(state, handle)?.to_csv() }))
        }
        Request::SampleSummary {
            sample: handle,
            quantiles,
        } => {
            let sample = sample(state, handle)?;
            if sample.size() == 0 {
                return Err("an empty sample has no statistics".into());
            }
            let mut means = Vec::new();
            let mut stdevs = Vec::new();
            let mut all: Vec<Vec<f64>> = vec![Vec::new(); quantiles.len()];
            let mut sorted = Vec::new();
            for cell in sample.cells() {
                let (mean, stdev) = ecf::mean_stdev(cell);
                means.push(mean);
                stdevs.push(stdev);
                if !quantiles.is_empty() {
                    sorted.clear();
                    sorted.extend_from_slice(cell);
                    sorted.sort_unstable_by(f64::total_cmp);
                    for (values, q) in all.iter_mut().zip(&quantiles) {
                        values.push(quantile(&sorted, *q));
                    }
                }
            }
            // every list is by time and, within a time, by variable
            Ok(json!({
                "size": sample.size(),
                "variables": sample.variables(),
                "times": sample.times(),
                "mean": means,
                "stdev": stdevs,
                "quantiles": all,
            }))
        }
        Request::SampleTrajectories {
            sample: handle,
            count,
        } => {
            let sample = sample(state, handle)?;
            let count = count.min(sample.size());
            // by replicate, time and variable
            let mut values = Vec::with_capacity(count * sample.n_cells());
            for replicate in 0..count {
                values.extend(sample.cells().iter().map(|cell| cell[replicate]));
            }
            Ok(json!({ "count": count, "values": values }))
        }
        Request::SampleDrop { sample } => {
            state.samples.remove(&sample);
            Ok(Value::Null)
        }
        Request::Ecf {
            sample: handle,
            time,
            variable,
            options,
            final_value,
            size,
        } => {
            let sample = sample(state, handle)?;
            if time >= sample.times().len() || variable >= sample.variables().len() {
                return Err(format!(
                    "the sample has no time {time} of the variable {variable}"
                ));
            }
            if options.count < 2 || options.count > 100_000 {
                return Err("an ECF has between 2 and 100000 evaluations".into());
            }
            let cell = sample.cell(time, variable);
            let cell = &cell[..size.unwrap_or(cell.len()).min(cell.len())];
            if cell.is_empty() {
                return Err("an empty sample has no ECF".into());
            }
            let last = final_value
                .unwrap_or_else(|| ecf::final_value(ecf::mean_stdev(cell).1, options.periods));
            Ok(json!({
                "final_value": last,
                "values": ecf::ecf(cell, last, options.count),
            }))
        }
        Request::Test {
            sample: handle,
            sampling,
        } => {
            let errors =
                reproducibility::sample_error(sample(state, handle)?, &sampling).map_err(text)?;
            serde_json::to_value(errors).map_err(|e| e.to_string())
        }
        Request::ModelerCreate { options } => {
            let modeler = Modeler::new(options).map_err(text)?;
            let mut answer = modeler_state(&modeler);
            state.next += 1;
            answer["modeler"] = json!(state.next);
            state.modelers.insert(state.next, modeler);
            Ok(answer)
        }
        Request::ModelerTest {
            modeler,
            sample: handle,
        } => {
            let sample = state
                .samples
                .get(&handle)
                .ok_or_else(|| format!("no sample {handle}"))?;
            let modeler = state
                .modelers
                .get_mut(&modeler)
                .ok_or_else(|| format!("no modeler {modeler}"))?;
            if modeler.next_size() != Some(sample.size()) {
                return Err(format!(
                    "the sample has {} replicates, the next size of the workflow is {:?}",
                    sample.size(),
                    modeler.next_size()
                ));
            }
            let test = serde_json::to_value(modeler.test(sample).map_err(text)?)
                .map_err(|e| e.to_string())?;
            let mut answer = modeler_state(modeler);
            answer["test"] = test;
            answer["errors"] = json!(modeler.last_errors().map(|errors| &errors.errors));
            Ok(answer)
        }
        Request::ModelerReport {
            modeler,
            sample: handle,
        } => {
            let sample = sample(state, handle)?;
            let modeler = state
                .modelers
                .get(&modeler)
                .ok_or_else(|| format!("no modeler {modeler}"))?;
            Ok(json!({ "report": modeler.report(sample).map_err(text)?.to_value() }))
        }
        Request::ModelerDrop { modeler } => {
            state.modelers.remove(&modeler);
            Ok(Value::Null)
        }
        Request::Compare {
            report,
            sample: handle,
            options,
        } => {
            let report = EfectReport::from_value(&report).map_err(text)?;
            let comparison =
                efect_core::compare(&report, sample(state, handle)?, &options).map_err(text)?;
            serde_json::to_value(comparison).map_err(|e| e.to_string())
        }
        Request::TestIncrement {
            sample: handle,
            sampling,
            increment,
        } => {
            let errors =
                reproducibility::increment_errors(sample(state, handle)?, &sampling, increment)
                    .map_err(text)?;
            Ok(json!({ "errors": errors }))
        }
        Request::SamplerCreate { size, sampling } => {
            let sampler = Sampler::new(size, &sampling).map_err(text)?;
            let mut answer = sampler_state(&sampler);
            state.next += 1;
            answer["sampler"] = json!(state.next);
            state.samplers.insert(state.next, sampler);
            Ok(answer)
        }
        Request::SamplerPush { sampler } => {
            let sampler = state
                .samplers
                .get_mut(&sampler)
                .ok_or_else(|| format!("no sampler {sampler}"))?;
            sampler.push(data).map_err(text)?;
            Ok(sampler_state(sampler))
        }
        Request::SamplerFinish { sampler } => {
            let sampler = state
                .samplers
                .remove(&sampler)
                .ok_or_else(|| format!("no sampler {sampler}"))?;
            serde_json::to_value(sampler.finish().map_err(text)?).map_err(|e| e.to_string())
        }
        Request::ModelerRecord { modeler, sampler } => {
            let modeler = state
                .modelers
                .get_mut(&modeler)
                .ok_or_else(|| format!("no modeler {modeler}"))?;
            let errors = state
                .samplers
                .remove(&sampler)
                .ok_or_else(|| format!("no sampler {sampler}"))?
                .finish()
                .map_err(text)?;
            if modeler.next_size() != Some(errors.size) {
                return Err(format!(
                    "the sampling is of {} replicates, the next size of the workflow is {:?}",
                    errors.size,
                    modeler.next_size()
                ));
            }
            let test = serde_json::to_value(modeler.record(errors)).map_err(|e| e.to_string())?;
            let mut answer = modeler_state(modeler);
            answer["test"] = test;
            answer["errors"] = json!(modeler.last_errors().map(|errors| &errors.errors));
            Ok(answer)
        }
        Request::ReportOfSample {
            sample: handle,
            options,
            error_mean,
            error_stdev,
            sig_figs,
        } => {
            let sample = sample(state, handle)?;
            let half = sample.subsample(0..sample.size() / 2);
            let report = EfectReport::new(&half, &options, error_mean, error_stdev, sig_figs)
                .map_err(text)?;
            Ok(json!({ "report": report.to_value() }))
        }
        Request::ReportPart { report, from, to } => {
            let report = EfectReport::from_value(&report).map_err(text)?;
            if from >= to || to > report.simulation_times.len() {
                return Err(format!("the report has no times from {from} to {to}"));
            }
            Ok(json!({ "report": report.part(from..to).to_value() }))
        }
        Request::ReportMerge { reports } => {
            let parts: Vec<EfectReport> = reports
                .iter()
                .map(EfectReport::from_value)
                .collect::<Result<_, _>>()
                .map_err(text)?;
            Ok(json!({ "report": EfectReport::merge(&parts).map_err(text)?.to_value() }))
        }
        Request::CuratorPrepare {
            report,
            sample: handle,
        } => {
            let report = EfectReport::from_value(&report).map_err(text)?;
            let own = curator::prepare(&report, sample(state, handle)?).map_err(text)?;
            let size = own.size();
            state.next += 1;
            state.samples.insert(state.next, own);
            Ok(json!({ "sample": state.next, "size": size }))
        }
        Request::CuratorSampling { report, options } => {
            let report = EfectReport::from_value(&report).map_err(text)?;
            serde_json::to_value(curator::sampling(&report, &options)).map_err(|e| e.to_string())
        }
        Request::CuratorDistance {
            report,
            sample: handle,
            seed,
        } => {
            let report = EfectReport::from_value(&report).map_err(text)?;
            let distance =
                curator::distance(&report, sample(state, handle)?, seed).map_err(text)?;
            serde_json::to_value(distance).map_err(|e| e.to_string())
        }
        Request::CuratorDecide {
            distances,
            sampler,
            alpha,
        } => {
            let distance = distances
                .into_iter()
                .reduce(Distance::merge)
                .ok_or("no distances")?;
            let errors = state
                .samplers
                .remove(&sampler)
                .ok_or_else(|| format!("no sampler {sampler}"))?
                .finish()
                .map_err(text)?;
            serde_json::to_value(curator::decide(distance, errors, alpha).map_err(text)?)
                .map_err(|e| e.to_string())
        }
        Request::ReportValidate { report } => {
            let report = EfectReport::from_value(&report).map_err(text)?;
            Ok(json!({
                "level": report.level,
                "version": report.version,
                "variables": report.variable_names,
                "times": report.simulation_times,
                "sample_size": report.sample_size,
                "ecf_count": report.ecf_nval,
                "error_mean": report.error_metric_mean,
                "error_stdev": report.error_metric_stdev,
                "sig_figs": report.sig_figs,
            }))
        }
    }
}

/// Answers the request `request`, the JSON of an operation, with the numbers `data`: the JSON
/// `{"ok": ...}` of its answer or `{"error": "..."}`.
#[must_use]
pub fn dispatch(request: &str, data: &[f64]) -> String {
    let outcome = serde_json::from_str::<Request>(request)
        .map_err(|e| format!("the request is no operation: {e}"))
        .and_then(|request| STATE.with_borrow_mut(|state| answer(state, request, data)));
    match outcome {
        Ok(value) => json!({ "ok": value }),
        Err(message) => json!({ "error": message }),
    }
    .to_string()
}

/// The layout of a buffer of `len` bytes, aligned for doubles.
fn layout(len: usize) -> Option<Layout> {
    Layout::from_size_align(len, 8).ok()
}

/// A buffer of `len` bytes for the caller to write into, aligned for doubles; the null
/// pointer for a length of zero, one above a gibibyte, or without memory.
///
/// # Safety
///
/// The caller frees the buffer with [`deallocate`] and the same length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn allocate(len: usize) -> *mut u8 {
    match layout(len) {
        // SAFETY: the layout is not of size zero
        Some(layout) if len > 0 && len <= MAX_INPUT => unsafe { alloc(layout) },
        _ => std::ptr::null_mut(),
    }
}

/// Gives a buffer of [`allocate`], or an answer of [`call`], back.
///
/// # Safety
///
/// `pointer` is a buffer of [`allocate`] or an answer of [`call`] which was not freed yet,
/// and `len` its length; a null pointer and a length of zero are ignored.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn deallocate(pointer: *mut u8, len: usize) {
    if pointer.is_null() || len == 0 {
        return;
    }
    if let Some(layout) = layout(len) {
        // SAFETY: the pointer is a buffer of exactly this length
        unsafe { dealloc(pointer, layout) }
    }
}

/// Answers one request.
///
/// Writes the length of the answer through `out_len` and gives back a buffer of exactly that
/// length, which the caller frees with [`deallocate`]; the null pointer without `out_len` or
/// without memory for the answer.
///
/// # Safety
///
/// `request` is `request_len` readable bytes, `data` is `data_len` readable doubles aligned
/// to 8 (or null with a length of zero), and `out_len` is one writable word or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn call(
    request: *const u8,
    request_len: usize,
    data: *const f64,
    data_len: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if out_len.is_null() {
        return std::ptr::null_mut();
    }
    let refusal = |message: &str| json!({ "error": message }).to_string();
    let answer = if request_len > MAX_INPUT || data_len > MAX_INPUT / 8 {
        refusal("an input of more than a gibibyte is refused unread")
    } else if request.is_null() || (data_len > 0 && (data.is_null() || !data.is_aligned())) {
        refusal("a request without text, or numbers which are not aligned doubles")
    } else {
        // SAFETY: the caller's buffers are as the contract of this function requires
        let (request, data) = unsafe {
            (
                std::slice::from_raw_parts(request, request_len),
                match data_len {
                    0 => &[][..],
                    _ => std::slice::from_raw_parts(data, data_len),
                },
            )
        };
        match str::from_utf8(request) {
            Ok(request) => dispatch(request, data),
            Err(_) => refusal("the request is no UTF-8 text"),
        }
    };
    let bytes = answer.into_bytes();
    // SAFETY: the answer is never empty, and `out_len` is one writable word
    unsafe {
        let buffer = allocate(bytes.len());
        if buffer.is_null() {
            *out_len = 0;
            return buffer;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len());
        *out_len = bytes.len();
        buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(request: Value, data: &[f64]) -> Value {
        let answer: Value = serde_json::from_str(&dispatch(&request.to_string(), data)).unwrap();
        assert!(answer.get("error").is_none(), "{answer}");
        answer["ok"].clone()
    }

    fn error(request: Value) -> String {
        let answer: Value = serde_json::from_str(&dispatch(&request.to_string(), &[])).unwrap();
        answer["error"].as_str().expect("an error").to_string()
    }

    /// `n` replicates of a normal value at two times.
    fn replicates(n: usize, seed: u64, mean: f64) -> Vec<f64> {
        let mut stream = efect_core::rng::Stream::new(seed);
        (0..n)
            .flat_map(|_| {
                let x = mean + stream.normal();
                [x, x * x]
            })
            .collect()
    }

    #[test]
    fn a_modeler_and_a_curator_work_through_the_requests() {
        let sample = ok(
            json!({"op": "sample_create", "variables": ["x"], "times": [0.0, 1.0]}),
            &[],
        )["sample"]
            .clone();
        let modeler = ok(json!({"op": "modeler_create"}), &[]);
        let handle = modeler["modeler"].clone();
        let mut next = modeler["next_size"].as_u64();
        let mut size = 0;
        let mut accepted = false;
        while let Some(target) = next {
            let all = replicates(target as usize, 1, 5.0);
            let pushed = ok(
                json!({"op": "sample_push", "sample": sample, "sig_figs": 6}),
                &all[2 * size..],
            );
            size = pushed["size"].as_u64().unwrap() as usize;
            let test = ok(
                json!({"op": "modeler_test", "modeler": handle, "sample": sample}),
                &[],
            );
            next = test["next_size"].as_u64();
            accepted = test["accepted"].as_bool().unwrap();
            assert_eq!(test["test"]["size"], json!(size));
        }
        assert!(accepted);
        let report = ok(
            json!({"op": "modeler_report", "modeler": handle, "sample": sample}),
            &[],
        )["report"]
            .clone();
        assert_eq!(report["sampleSize"], json!(size / 2));
        let summary = ok(json!({"op": "report_validate", "report": report}), &[]);
        assert_eq!(summary["variables"], json!(["x"]));

        // a curator with replicates of their own, of the same and of another distribution
        for (mean, reproduced) in [(5.0, true), (5.5, false)] {
            let own = ok(
                json!({"op": "sample_create", "variables": ["x"], "times": [0.0, 1.0]}),
                &[],
            )["sample"]
                .clone();
            ok(
                json!({"op": "sample_push", "sample": own}),
                &replicates(size, 2, mean),
            );
            let comparison = ok(
                json!({"op": "compare", "report": report, "sample": own}),
                &[],
            );
            assert_eq!(comparison["reproduced"], json!(reproduced), "{comparison}");
            ok(json!({"op": "sample_drop", "sample": own}), &[]);
        }

        let summary = ok(
            json!({"op": "sample_summary", "sample": sample, "quantiles": [0.5]}),
            &[],
        );
        assert!((summary["mean"][0].as_f64().unwrap() - 5.0).abs() < 0.1);
        assert!((summary["quantiles"][0][0].as_f64().unwrap() - 5.0).abs() < 0.1);
        let ecf = ok(
            json!({"op": "ecf", "sample": sample, "time": 0, "variable": 0}),
            &[],
        );
        assert_eq!(ecf["values"].as_array().unwrap().len(), 200);
        let trajectories = ok(
            json!({"op": "sample_trajectories", "sample": sample, "count": 3}),
            &[],
        );
        assert_eq!(trajectories["values"].as_array().unwrap().len(), 6);
        let csv = ok(json!({"op": "sample_csv", "sample": sample}), &[]);
        let read = ok(json!({"op": "sample_from_csv", "csv": csv["csv"]}), &[]);
        assert_eq!(read["size"], json!(size));
    }

    #[test]
    fn the_parts_of_a_sample_give_the_answers_of_the_whole() {
        let all = replicates(3000, 4, 5.0);
        let create = |times: Value, values: &[f64]| {
            let sample = ok(
                json!({"op": "sample_create", "variables": ["x"], "times": times}),
                &[],
            )["sample"]
                .clone();
            ok(json!({"op": "sample_push", "sample": sample}), values);
            sample
        };
        let whole = create(json!([0.0, 1.0]), &all);
        let column = |t: usize| -> Vec<f64> { all.chunks(2).map(|row| row[t]).collect() };
        let parts = [
            create(json!([0.0]), &column(0)),
            create(json!([1.0]), &column(1)),
        ];

        // the test for reproducibility, increment by increment over the parts
        let sample_parts = |parts: &[Value], sampling: &Value| -> Value {
            let mut sampler = ok(
                json!({"op": "sampler_create", "size": 3000, "sampling": sampling}),
                &[],
            );
            let handle = sampler["sampler"].clone();
            while let Some(increment) = sampler["next"].as_u64() {
                let mut errors = vec![0.0f64; 100];
                for part in parts {
                    let answer = ok(
                        json!({"op": "test_increment", "sample": part, "sampling": sampling,
                               "increment": increment}),
                        &[],
                    );
                    for (e, part) in errors.iter_mut().zip(answer["errors"].as_array().unwrap()) {
                        *e = e.max(part.as_f64().unwrap());
                    }
                }
                sampler = ok(json!({"op": "sampler_push", "sampler": handle}), &errors);
            }
            handle
        };
        let sampler = sample_parts(&parts, &json!({}));
        let errors = ok(json!({"op": "sampler_finish", "sampler": sampler}), &[]);
        let expected = ok(json!({"op": "test", "sample": whole}), &[]);
        assert_eq!(errors, expected);

        // the report of the parts
        let report_of = |sample: &Value| {
            ok(
                json!({"op": "report_of_sample", "sample": sample, "error_mean": 0.05,
                       "error_stdev": 0.005, "sig_figs": 6}),
                &[],
            )["report"]
                .clone()
        };
        let report = report_of(&whole);
        let merged = ok(
            json!({"op": "report_merge", "reports": [report_of(&parts[0]), report_of(&parts[1])]}),
            &[],
        )["report"]
            .clone();
        assert_eq!(merged, report);

        // the test of a curator over the parts
        let expected = ok(
            json!({"op": "compare", "report": report, "sample": whole}),
            &[],
        );
        let sampling = ok(json!({"op": "curator_sampling", "report": report}), &[]);
        let mut distances = Vec::new();
        let mut prepared = Vec::new();
        for (t, part) in parts.iter().enumerate() {
            let piece = ok(
                json!({"op": "report_part", "report": report, "from": t, "to": t + 1}),
                &[],
            )["report"]
                .clone();
            let own = ok(
                json!({"op": "curator_prepare", "report": piece, "sample": part}),
                &[],
            )["sample"]
                .clone();
            distances.push(ok(
                json!({"op": "curator_distance", "report": piece, "sample": own}),
                &[],
            ));
            prepared.push(own);
        }
        let sampler = sample_parts(&prepared, &sampling);
        let comparison = ok(
            json!({"op": "curator_decide", "distances": distances, "sampler": sampler}),
            &[],
        );
        assert_eq!(comparison, expected);
    }

    #[test]
    fn a_failure_is_an_answer() {
        assert!(error(json!({"op": "nothing"})).contains("no operation"));
        assert!(error(json!({"op": "test", "sample": 999})).contains("no sample 999"));
        assert!(
            error(json!({"op": "sample_create", "variables": [], "times": []}))
                .contains("needs a variable")
        );
        assert!(error(json!({"op": "report_validate", "report": {}})).contains("missing"));
        assert_eq!(ok(json!({"op": "about"}), &[])["efect_level"], json!(0));
    }

    #[test]
    fn the_buffers_cross_the_boundary() {
        let request = json!({"op": "about"}).to_string();
        unsafe {
            let buffer = allocate(request.len());
            std::ptr::copy_nonoverlapping(request.as_ptr(), buffer, request.len());
            let mut len = 0usize;
            let answer = call(buffer, request.len(), std::ptr::null(), 0, &mut len);
            let text = std::str::from_utf8(std::slice::from_raw_parts(answer, len)).unwrap();
            assert!(text.contains("\"ok\""), "{text}");
            deallocate(answer, len);
            deallocate(buffer, request.len());
            assert!(allocate(0).is_null());
            assert!(call(buffer, 0, std::ptr::null(), 0, std::ptr::null_mut()).is_null());
        }
    }
}
