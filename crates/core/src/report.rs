//! The EFECT report: the data a modeler publishes with a model so that others can test
//! whether they reproduce its stochastic results.
//!
//! The report holds the names of the variables, the simulation times, the size of the
//! reported sample, the ECF of every variable at every time with the final value of its
//! transform variable, the mean and the standard deviation of the EFECT error of the test
//! for reproducibility, and the significant figures of the results.
//!
//! The JSON of a report is the one of `libSSR` (`EFECTReport.to_json`), so a report of
//! either tool is read by the other.

use serde_json::{Map, Value, json};

use crate::ecf::{self, EcfOptions};
use crate::{EFECT_LEVEL, EFECT_VERSION, Error, Sample};

/// An EFECT report.
#[derive(Debug, Clone, PartialEq)]
pub struct EfectReport {
    /// The EFECT level.
    pub level: u32,
    /// The EFECT version.
    pub version: u32,
    /// The names of the variables.
    pub variable_names: Vec<String>,
    /// The simulation times.
    pub simulation_times: Vec<f64>,
    /// The size of the reported sample: half the size of the sample which passed the test
    /// for reproducibility.
    pub sample_size: usize,
    /// The number of evaluations of every ECF.
    pub ecf_nval: usize,
    /// The ECF evaluations, by time, variable and evaluation: the real and the imaginary
    /// part (`times * variables * ecf_nval * 2` values).
    pub ecf_evals: Vec<f64>,
    /// The final value of the transform variable, by time and variable.
    pub ecf_tval: Vec<f64>,
    /// The mean of the EFECT error of the test for reproducibility.
    pub error_metric_mean: f64,
    /// The standard deviation of the EFECT error of the test for reproducibility.
    pub error_metric_stdev: f64,
    /// The significant figures of the results.
    pub sig_figs: u32,
}

/// A double as Python prints it (`str(float)`), which names the times in the JSON of a
/// report: the shortest digits which give the double back, with a two digit exponent.
fn python_float(x: f64) -> String {
    let text = format!("{x:?}");
    match text.split_once('e') {
        Some((mantissa, exponent)) => {
            let (sign, digits) = match exponent.strip_prefix('-') {
                Some(digits) => ('-', digits),
                None => ('+', exponent),
            };
            format!("{mantissa}e{sign}{digits:0>2}")
        }
        None => text,
    }
}

impl EfectReport {
    /// The report of `sample`, the reported half of a sample which passed the test for
    /// reproducibility with the mean and the standard deviation of the EFECT error given.
    ///
    /// # Errors
    ///
    /// For an empty sample or an ECF without evaluations.
    pub fn new(
        sample: &Sample,
        options: &EcfOptions,
        error_metric_mean: f64,
        error_metric_stdev: f64,
        sig_figs: u32,
    ) -> Result<Self, Error> {
        if sample.size() == 0 {
            return Err(Error::invalid("an empty sample has no report"));
        }
        let cells = crate::map_cells(sample.cells(), |cell| {
            let (_, stdev) = ecf::mean_stdev(cell);
            let last = ecf::final_value(stdev, options.periods);
            (last, ecf::ecf(cell, last, options.count))
        });
        let mut ecf_evals = Vec::with_capacity(sample.n_cells() * options.count * 2);
        let mut ecf_tval = Vec::with_capacity(sample.n_cells());
        for (last, evals) in cells {
            ecf_tval.push(last);
            ecf_evals.extend(evals);
        }
        let report = Self {
            level: EFECT_LEVEL,
            version: EFECT_VERSION,
            variable_names: sample.variables().to_vec(),
            simulation_times: sample.times().to_vec(),
            sample_size: sample.size(),
            ecf_nval: options.count,
            ecf_evals,
            ecf_tval,
            error_metric_mean,
            error_metric_stdev,
            sig_figs,
        };
        report.validate()?;
        Ok(report)
    }

    /// The ECF of the time `time` and the variable `variable`: the real and the imaginary
    /// part of every evaluation, interleaved.
    #[must_use]
    pub fn ecf(&self, time: usize, variable: usize) -> &[f64] {
        let width = 2 * self.ecf_nval;
        let at = (time * self.variable_names.len() + variable) * width;
        &self.ecf_evals[at..at + width]
    }

    /// The final value of the transform variable of the time `time` and the variable
    /// `variable`.
    #[must_use]
    pub fn final_value(&self, time: usize, variable: usize) -> f64 {
        self.ecf_tval[time * self.variable_names.len() + variable]
    }

    /// The part of the report at the times of the indices `times`.
    ///
    /// # Panics
    ///
    /// If the range exceeds the times of the report.
    #[must_use]
    pub fn part(&self, times: std::ops::Range<usize>) -> Self {
        let n = self.variable_names.len();
        let k = n * 2 * self.ecf_nval;
        Self {
            simulation_times: self.simulation_times[times.clone()].to_vec(),
            ecf_evals: self.ecf_evals[times.start * k..times.end * k].to_vec(),
            ecf_tval: self.ecf_tval[times.start * n..times.end * n].to_vec(),
            variable_names: self.variable_names.clone(),
            ..*self
        }
    }

    /// The report of `parts`, reports of the same sample at times which follow each other.
    ///
    /// # Errors
    ///
    /// Without parts, or for parts which differ in more than their times.
    pub fn merge(parts: &[Self]) -> Result<Self, Error> {
        let Some(first) = parts.first() else {
            return Err(Error::report("no parts of a report"));
        };
        let mut merged = first.clone();
        for part in &parts[1..] {
            if part.variable_names != first.variable_names
                || part.sample_size != first.sample_size
                || part.ecf_nval != first.ecf_nval
                || part.sig_figs != first.sig_figs
                || part.level != first.level
                || part.version != first.version
                || part.error_metric_mean != first.error_metric_mean
                || part.error_metric_stdev != first.error_metric_stdev
            {
                return Err(Error::report("the parts are not of one report"));
            }
            merged.simulation_times.extend(&part.simulation_times);
            merged.ecf_evals.extend(&part.ecf_evals);
            merged.ecf_tval.extend(&part.ecf_tval);
        }
        merged.validate()?;
        Ok(merged)
    }

    /// Checks that the report is complete and consistent.
    ///
    /// # Errors
    ///
    /// With the first inconsistency.
    pub fn validate(&self) -> Result<(), Error> {
        let (nt, nv) = (self.simulation_times.len(), self.variable_names.len());
        if nv == 0 || nt == 0 {
            return Err(Error::report("no variable names or simulation times"));
        }
        for (i, name) in self.variable_names.iter().enumerate() {
            if self.variable_names[..i].contains(name) {
                return Err(Error::report(format!("the variable {name} is repeated")));
            }
        }
        for (i, time) in self.simulation_times.iter().enumerate() {
            if !time.is_finite() {
                return Err(Error::report(format!(
                    "the simulation time {time} is not finite"
                )));
            }
            if self.simulation_times[..i].contains(time) {
                return Err(Error::report(format!(
                    "the simulation time {time} is repeated"
                )));
            }
        }
        if self.sample_size == 0 {
            return Err(Error::report("the sample size is not positive"));
        }
        if self.ecf_nval == 0 {
            return Err(Error::report(
                "the number of ECF evaluations is not positive",
            ));
        }
        if self.ecf_evals.len() != nt * nv * self.ecf_nval * 2 {
            return Err(Error::report(format!(
                "{} ECF values for {nt} times, {nv} variables and {} evaluations",
                self.ecf_evals.len(),
                self.ecf_nval
            )));
        }
        if self.ecf_tval.len() != nt * nv {
            return Err(Error::report(format!(
                "{} final transform variable values for {nt} times and {nv} variables",
                self.ecf_tval.len()
            )));
        }
        if self.ecf_evals.iter().any(|x| !x.is_finite()) {
            return Err(Error::report("an ECF evaluation is not finite"));
        }
        if self.ecf_tval.iter().any(|x| !(x.is_finite() && *x > 0.0)) {
            return Err(Error::report(
                "a final transform variable value is not positive",
            ));
        }
        if !(self.error_metric_mean.is_finite() && self.error_metric_mean >= 0.0) {
            return Err(Error::report("the error metric mean is negative"));
        }
        if !(self.error_metric_stdev.is_finite() && self.error_metric_stdev >= 0.0) {
            return Err(Error::report(
                "the error metric standard deviation is negative",
            ));
        }
        if self.sig_figs == 0 {
            return Err(Error::report("the significant figures are not positive"));
        }
        Ok(())
    }

    /// The JSON value of the report, in the form of `libSSR`.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut evaluations = Map::new();
        let mut finals = Map::new();
        for (i, time) in self.simulation_times.iter().enumerate() {
            let mut evaluations_t = Map::new();
            let mut finals_t = Map::new();
            for (j, name) in self.variable_names.iter().enumerate() {
                evaluations_t.insert(name.clone(), json!(self.ecf(i, j)));
                finals_t.insert(name.clone(), json!(self.final_value(i, j)));
            }
            evaluations.insert(python_float(*time), Value::Object(evaluations_t));
            finals.insert(python_float(*time), Value::Object(finals_t));
        }
        json!({
            "level": self.level,
            "version": self.version,
            "variableNames": self.variable_names,
            "simulationTimes": self.simulation_times,
            "sampleSize": self.sample_size,
            "ecfEvaluations": evaluations,
            "ecfFinalTransformVarVals": finals,
            "ecfNumberOfEvaluations": self.ecf_nval,
            "errorMetricMean": self.error_metric_mean,
            "errorMetricStDev": self.error_metric_stdev,
            "numberOfSigFigs": self.sig_figs,
        })
    }

    /// The JSON text of the report.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.to_value()).expect("a report of finite numbers")
    }

    /// Reads the JSON value of a report.
    ///
    /// # Errors
    ///
    /// For a value which is no complete and consistent report.
    pub fn from_value(value: &Value) -> Result<Self, Error> {
        let field = |name: &str| {
            value
                .get(name)
                .ok_or_else(|| Error::report(format!("the field {name} is missing")))
        };
        let wrong =
            |name: &str, what: &str| Error::report(format!("the field {name} is no {what}"));
        let integer = |name: &str| -> Result<u64, Error> {
            field(name)?
                .as_u64()
                .ok_or_else(|| wrong(name, "nonnegative integer"))
        };
        let number = |name: &str| -> Result<f64, Error> {
            field(name)?.as_f64().ok_or_else(|| wrong(name, "number"))
        };
        let object = |name: &str| -> Result<&Map<String, Value>, Error> {
            field(name)?
                .as_object()
                .ok_or_else(|| wrong(name, "object"))
        };
        let variable_names: Vec<String> = field("variableNames")?
            .as_array()
            .and_then(|names| {
                names
                    .iter()
                    .map(|name| name.as_str().map(str::to_string))
                    .collect()
            })
            .ok_or_else(|| wrong("variableNames", "list of names"))?;
        let simulation_times: Vec<f64> = field("simulationTimes")?
            .as_array()
            .and_then(|times| times.iter().map(Value::as_f64).collect())
            .ok_or_else(|| wrong("simulationTimes", "list of numbers"))?;
        let ecf_nval = integer("ecfNumberOfEvaluations")? as usize;
        // the times name the entries by their text, which a writer other than Python may
        // print differently: an entry is the one whose name parses to the time
        let of_time =
            |name: &str, map: &'_ Map<String, Value>, time: f64| -> Result<Value, Error> {
                map.get(&python_float(time))
                    .or_else(|| {
                        map.iter()
                            .find(|(key, _)| key.parse::<f64>().is_ok_and(|t| t == time))
                            .map(|(_, entry)| entry)
                    })
                    .cloned()
                    .ok_or_else(|| Error::report(format!("{name} has no entry of the time {time}")))
            };
        let evaluations = object("ecfEvaluations")?;
        let finals = object("ecfFinalTransformVarVals")?;
        let mut ecf_evals = Vec::new();
        let mut ecf_tval = Vec::new();
        for time in &simulation_times {
            let evaluations_t = of_time("ecfEvaluations", evaluations, *time)?;
            let finals_t = of_time("ecfFinalTransformVarVals", finals, *time)?;
            for name in &variable_names {
                let missing = |field: &str| {
                    Error::report(format!(
                        "{field} has no numbers of the variable {name} at the time {time}"
                    ))
                };
                let values: Vec<f64> = evaluations_t
                    .get(name)
                    .and_then(Value::as_array)
                    .and_then(|values| values.iter().map(Value::as_f64).collect())
                    .ok_or_else(|| missing("ecfEvaluations"))?;
                if values.len() != 2 * ecf_nval {
                    return Err(Error::report(format!(
                        "the ECF of the variable {name} at the time {time} has {} values for {ecf_nval} evaluations",
                        values.len()
                    )));
                }
                ecf_evals.extend(values);
                ecf_tval.push(
                    finals_t
                        .get(name)
                        .and_then(Value::as_f64)
                        .ok_or_else(|| missing("ecfFinalTransformVarVals"))?,
                );
            }
        }
        let report = Self {
            level: integer("level")? as u32,
            version: integer("version")? as u32,
            variable_names,
            simulation_times,
            sample_size: integer("sampleSize")? as usize,
            ecf_nval,
            ecf_evals,
            ecf_tval,
            error_metric_mean: number("errorMetricMean")?,
            error_metric_stdev: number("errorMetricStDev")?,
            sig_figs: integer("numberOfSigFigs")? as u32,
        };
        report.validate()?;
        Ok(report)
    }

    /// Reads the JSON text of a report.
    ///
    /// # Errors
    ///
    /// For a text which is no JSON of a complete and consistent report.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let value: Value =
            serde_json::from_str(text).map_err(|e| Error::report(format!("no JSON: {e}")))?;
        Self::from_value(&value)
    }
}

/// A report of any test: the one of EFECT, which is the report of `libSSR`, or one of the
/// tests `ks` and `joint`, which name their test in the field `test`.
#[derive(Debug, Clone, PartialEq)]
pub enum Report {
    /// The report of the test `efect`.
    Efect(EfectReport),
    /// The report of the test `ks`.
    Ks(crate::KsReport),
    /// The report of the test `joint`.
    Joint(crate::JointReport),
}

impl Report {
    /// The name of the test of the report: `efect`, `ks` or `joint`.
    #[must_use]
    pub fn test(&self) -> &'static str {
        match self {
            Self::Efect(_) => "efect",
            Self::Ks(_) => "ks",
            Self::Joint(_) => "joint",
        }
    }

    /// Reads the JSON value of a report, of the test its content names.
    ///
    /// # Errors
    ///
    /// For a value which is no complete and consistent report of a known test.
    pub fn from_value(value: &Value) -> Result<Self, Error> {
        match value.get("test") {
            None => EfectReport::from_value(value).map(Self::Efect),
            Some(Value::String(test)) if test == "ks" => {
                crate::KsReport::from_value(value).map(Self::Ks)
            }
            Some(Value::String(test)) if test == "joint" => {
                crate::JointReport::from_value(value).map(Self::Joint)
            }
            Some(test) => Err(Error::report(format!(
                "the test {test} of the report is not known: a report is one of EFECT \
                 (without the field), ks or joint"
            ))),
        }
    }

    /// Reads the JSON text of a report, of the test its content names.
    ///
    /// # Errors
    ///
    /// For a text which is no complete and consistent report of a known test.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let value: Value = serde_json::from_str(text).map_err(|e| Error::report(e.to_string()))?;
        Self::from_value(&value)
    }

    /// The JSON text of the report.
    #[must_use]
    pub fn to_json(&self) -> String {
        match self {
            Self::Efect(report) => report.to_json(),
            Self::Ks(report) => report.to_json(),
            Self::Joint(report) => report.to_json(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Sample {
        let mut stream = crate::rng::Stream::new(5);
        let mut sample =
            Sample::new(vec!["S".into(), "I".into()], vec![0.0, 0.5, 1e-5, 2.5e17]).unwrap();
        for _ in 0..50 {
            let values: Vec<f64> = (0..8).map(|_| 10.0 + stream.normal()).collect();
            sample.push(&values).unwrap();
        }
        sample
    }

    #[test]
    fn a_report_survives_its_json() {
        let options = EcfOptions {
            count: 7,
            periods: 3.0,
        };
        let report = EfectReport::new(&sample(), &options, 0.05, 0.006, 6).unwrap();
        assert_eq!(report.sample_size, 50);
        assert_eq!(report.ecf(3, 1).len(), 14);
        assert_eq!(report.ecf(0, 0)[..2], [1.0, 0.0]);
        let text = report.to_json();
        assert_eq!(EfectReport::from_json(&text).unwrap(), report);
        // the times are named as Python prints them
        let value = report.to_value();
        let keys: Vec<&String> = value["ecfEvaluations"]
            .as_object()
            .unwrap()
            .keys()
            .collect();
        for key in ["0.0", "0.5", "1e-05", "2.5e+17"] {
            assert!(keys.iter().any(|k| *k == key), "{key} of {keys:?}");
        }
    }

    #[test]
    fn an_inconsistent_report_is_refused() {
        let report = EfectReport::new(&sample(), &EcfOptions::default(), 0.05, 0.006, 6).unwrap();
        let mut value = report.to_value();
        value["ecfNumberOfEvaluations"] = json!(99);
        let error = EfectReport::from_value(&value).unwrap_err();
        assert!(error.to_string().contains("99 evaluations"), "{error}");
        let mut value = report.to_value();
        value.as_object_mut().unwrap().remove("sampleSize");
        assert!(EfectReport::from_value(&value).is_err());
        assert!(EfectReport::from_json("[]").is_err());
        let mut broken = report.clone();
        broken.sig_figs = 0;
        assert!(broken.validate().is_err());
    }
}
