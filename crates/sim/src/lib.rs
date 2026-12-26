//! The replicates of an EFECT analysis from an SBML model, simulated with sbmlsim-core.
//!
//! A [`Simulator`] compiles a model once and simulates replicates of it in parallel, one
//! engine instance per thread. The replicate `i` is the point `i` of a prepared request of
//! sbmlsim-core: it has the child seed `i` of the seed of the simulator, so its values do
//! not depend on the number of threads or on the replicates simulated before it.
//!
//! The replicates differ by the firings of the stochastic simulation of Gillespie
//! ([`Method::Gillespie`]), by the draws of the distributions of the initial assignments of
//! the model (the package distrib of SBML, with either method), or by both.

use std::sync::Arc;

use efect_core::{Error as EfectError, Sample, Source};
use sbmlsim_abi::{EntityKind, IntegratorSettings, Output, SIMULATION_CONTRACT, SimulationRequest};
use sbmlsim_batch::Workers;
use sbmlsim_host::{ModuleCache, NativeRuntime};

/// The method of the simulation of a replicate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// The stochastic simulation algorithm of Gillespie.
    #[default]
    Gillespie,
    /// The deterministic integration, of a model whose initial assignments draw from
    /// distributions.
    Deterministic,
}

/// What a simulator simulates.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Setup {
    /// The method.
    pub method: Method,
    /// The variables: selections of sbmlsim-core, the id of a species for its amount and
    /// `[id]` for its concentration. Empty for every species which reactions or rules
    /// change, as amounts.
    pub variables: Vec<String>,
    /// The simulation times, ascending from the time 0 on, at which the model starts.
    pub times: Vec<f64>,
    /// The seed of the replicates.
    pub seed: u64,
    /// The number of threads, every CPU without.
    pub threads: Option<usize>,
    /// Values set before the initialization of the model, by id.
    pub values: Vec<(String, f64)>,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            method: Method::Gillespie,
            variables: Vec::new(),
            times: Vec::new(),
            seed: 0,
            threads: None,
            values: Vec::new(),
        }
    }
}

/// `count` evenly spaced times from 0 to `end`.
#[must_use]
pub fn uniform_times(end: f64, steps: usize) -> Vec<f64> {
    (0..=steps)
        .map(|i| end * i as f64 / steps.max(1) as f64)
        .collect()
}

/// An error of a simulator.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The setup is not usable.
    #[error("invalid setup: {0}")]
    Setup(String),
    /// The model does not load, or the request is refused.
    #[error("{0}")]
    Model(String),
    /// A replicate failed.
    #[error("the replicate {replicate} failed: {message}")]
    Replicate {
        /// The index of the replicate.
        replicate: u64,
        /// The error of the engine.
        message: String,
    },
}

/// A simulator of the replicates of a model.
pub struct Simulator {
    workers: Workers,
    prepared: sbmlsim_host::PreparedSimulation,
    variables: Vec<String>,
    times: Vec<f64>,
}

impl Simulator {
    /// Compiles the SBML model and prepares the simulation of its replicates.
    ///
    /// # Errors
    ///
    /// If the setup is not usable, the model does not compile or the engine refuses the
    /// simulation, e.g. the method of Gillespie for a model with events.
    pub fn new(sbml: &str, setup: &Setup) -> Result<Self, Error> {
        if setup.times.is_empty() {
            return Err(Error::Setup("no simulation times".into()));
        }
        if setup.times[0] < 0.0
            || setup.times.iter().any(|t| !t.is_finite())
            || !setup.times.windows(2).all(|w| w[0] < w[1])
        {
            return Err(Error::Setup(
                "the simulation times ascend from the time 0 on".into(),
            ));
        }
        let model = |e: &dyn std::fmt::Display| Error::Model(e.to_string());
        let runtime = NativeRuntime::new(None, ModuleCache::Default).map_err(|e| model(&e))?;
        let loaded = Arc::new(
            runtime
                .load_sbml(sbml, &[])
                .map_err(|e| model(&format!("{e:#}")))?,
        );
        let variables = if setup.variables.is_empty() {
            let species: Vec<String> = loaded
                .description()
                .states
                .iter()
                .filter(|state| matches!(state.kind, EntityKind::Species { .. }))
                .map(|state| state.id.clone())
                .collect();
            if species.is_empty() {
                return Err(Error::Setup(
                    "the model has no species which changes: name the variables".into(),
                ));
            }
            species
        } else {
            setup.variables.clone()
        };
        let mut selections = vec!["time".to_string()];
        selections.extend(variables.iter().cloned());
        let request = SimulationRequest {
            contract: SIMULATION_CONTRACT.to_string(),
            start: 0.0,
            end: *setup.times.last().expect("a time"),
            output: Output::Times(setup.times.clone()),
            preinit: setup.values.clone(),
            changes: vec![],
            steady_state: None,
            steady_state_after: None,
            before_events: false,
            selections,
            settings: IntegratorSettings {
                method: match setup.method {
                    Method::Gillespie => sbmlsim_abi::Method::Gillespie,
                    Method::Deterministic => sbmlsim_abi::Method::Deterministic,
                },
                ..IntegratorSettings::default()
            },
            seed: Some(setup.seed),
            sensitivities: vec![],
            linear_sensitivities: Vec::new(),
            local_errors: false,
            root_guard: None,
        };
        let prepared = loaded
            .prepare(&request, &[])
            .map_err(|e| model(&format!("{e:#}")))?;
        let threads = sbmlsim_batch::thread_count(setup.threads.map(|n| n as i64))
            .map_err(|e| Error::Setup(e.to_string()))?;
        let workers = Workers::new(loaded, threads).map_err(|e| model(&e))?;
        Ok(Self {
            workers,
            prepared,
            variables,
            times: setup.times.clone(),
        })
    }

    /// The variables of the replicates.
    #[must_use]
    pub fn variables(&self) -> &[String] {
        &self.variables
    }

    /// The simulation times of the replicates.
    #[must_use]
    pub fn times(&self) -> &[f64] {
        &self.times
    }

    /// An empty sample of the variables and times of the simulator.
    ///
    /// # Panics
    ///
    /// Never: the variables and times of a simulator are the ones of a sample.
    #[must_use]
    pub fn sample(&self) -> Sample {
        Sample::new(self.variables.clone(), self.times.clone())
            .expect("the variables and the times of a simulator")
    }

    /// Simulates the replicates `replicates` and gives their values, the trajectory of each
    /// replicate a row per time with a value per variable.
    ///
    /// # Errors
    ///
    /// With the first replicate which fails.
    pub fn replicates(&self, replicates: std::ops::Range<u64>) -> Result<Vec<f64>, Error> {
        let points: Vec<u64> = replicates.clone().collect();
        let (n_times, n_variables) = (self.times.len(), self.variables.len());
        let outcomes = self.workers.map(&points, |instance, point| {
            let result = instance.simulate_prepared_at(&self.prepared, &[], *point)?;
            let columns = n_variables + 1;
            if result.n_rows != n_times || result.values.len() != n_times * columns {
                return Err(sbmlsim_abi::EngineError::Internal(format!(
                    "{} rows for {n_times} simulation times",
                    result.n_rows
                )));
            }
            let mut values = Vec::with_capacity(n_times * n_variables);
            for row in result.values.chunks_exact(columns) {
                values.extend_from_slice(&row[1..]);
            }
            Ok(values)
        });
        let mut values = Vec::with_capacity(points.len() * n_times * n_variables);
        for (replicate, outcome) in replicates.zip(outcomes) {
            values.extend(outcome.map_err(|e| Error::Replicate {
                replicate,
                message: e.to_string(),
            })?);
        }
        Ok(values)
    }
}

impl Source for Simulator {
    fn extend(&mut self, sample: &mut Sample, count: usize) -> Result<(), EfectError> {
        let first = sample.size() as u64;
        // in chunks, so the values of a large sample are not held twice
        const CHUNK: u64 = 4096;
        let end = first + count as u64;
        let mut from = first;
        while from < end {
            let to = (from + CHUNK).min(end);
            let values = self
                .replicates(from..to)
                .map_err(|e| EfectError::Source(e.to_string()))?;
            sample.push(&values)?;
            from = to;
        }
        Ok(())
    }
}
