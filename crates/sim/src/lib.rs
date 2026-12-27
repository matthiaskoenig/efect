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
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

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

/// What the method of Gillespie does with a kinetic law which is negative: the net rate of
/// a reaction whose reverse direction dominates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NegativePropensity {
    /// The replicate fails, naming the reaction.
    #[default]
    Error,
    /// The reaction fires in its reverse direction with the absolute value of its kinetic
    /// law as its propensity. This is the process with the net rate as its one channel. It
    /// is the process of the reversible reaction only where one of its directions vanishes:
    /// for a law which is forward minus backward mass action it leaves out the firings of
    /// the two directions which cancel, so it has less noise, and none at an equilibrium.
    Reverse,
}

impl NegativePropensity {
    /// Whether it is the error, the default which is not serialized.
    #[must_use]
    pub fn is_error(&self) -> bool {
        *self == Self::Error
    }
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
    /// What a negative kinetic law does with the method of Gillespie; the deterministic
    /// method ignores it.
    #[serde(skip_serializing_if = "NegativePropensity::is_error")]
    pub negative_propensity: NegativePropensity,
    /// The system size of the method of Gillespie: the number of particles which one unit of
    /// the amounts of the model stands for, a positive and finite number. An amount `x` of
    /// the model is `system_size * x` particles, the propensity of a reaction is
    /// `system_size` times its kinetic law at the values of the model, and a firing changes
    /// an amount by the stoichiometry over `system_size`. Every value stays in the units of
    /// the model. `None` is the model as it is written: its amounts are the particles. The
    /// deterministic method ignores it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_size: Option<f64>,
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
            negative_propensity: NegativePropensity::Error,
            system_size: None,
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

/// What a simulator did so far: the work and the time of its simulations, measured around
/// them.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Throughput {
    /// The threads of the simulations.
    pub threads: usize,
    /// The seconds the model took to load, compile and prepare.
    pub compile_seconds: f64,
    /// The replicates simulated.
    pub replicates: u64,
    /// The seconds of the simulations, as a clock on the wall measures them.
    pub simulation_seconds: f64,
    /// The firings of reactions in the replicates, with the method of Gillespie.
    pub firings: Option<u64>,
    /// The values of the replicates: one per replicate, time and variable.
    pub values: u64,
}

impl Throughput {
    /// The replicates simulated in a second, `None` before a simulation.
    #[must_use]
    pub fn replicates_per_second(&self) -> Option<f64> {
        (self.simulation_seconds > 0.0).then(|| self.replicates as f64 / self.simulation_seconds)
    }

    /// The firings of reactions in a second, with the method of Gillespie.
    #[must_use]
    pub fn firings_per_second(&self) -> Option<f64> {
        let firings = self.firings?;
        (self.simulation_seconds > 0.0).then(|| firings as f64 / self.simulation_seconds)
    }
}

/// A simulator of the replicates of a model.
pub struct Simulator {
    workers: Workers,
    prepared: sbmlsim_host::PreparedSimulation,
    variables: Vec<String>,
    times: Vec<f64>,
    stochastic: bool,
    compile_seconds: f64,
    replicates: AtomicU64,
    firings: AtomicU64,
    nanoseconds: AtomicU64,
}

impl Simulator {
    /// Compiles the SBML model and prepares the simulation of its replicates.
    ///
    /// # Errors
    ///
    /// If the setup is not usable, the model does not compile or the engine refuses the
    /// simulation, e.g. the method of Gillespie for a model with a rate rule.
    pub fn new(sbml: &str, setup: &Setup) -> Result<Self, Error> {
        let started = Instant::now();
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
        if let Some(size) = setup.system_size
            && !(size.is_finite() && size > 0.0)
        {
            return Err(Error::Setup(format!(
                "the system size is a positive and finite number, not {size}"
            )));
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
        // the table of a simulation of sbmlsim-core always begins with the column of the time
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
                negative_propensity: match setup.negative_propensity {
                    NegativePropensity::Error => sbmlsim_abi::NegativePropensity::Error,
                    NegativePropensity::Reverse => sbmlsim_abi::NegativePropensity::Reverse,
                },
                system_size: setup.system_size,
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
            stochastic: setup.method == Method::Gillespie,
            compile_seconds: started.elapsed().as_secs_f64(),
            replicates: AtomicU64::new(0),
            firings: AtomicU64::new(0),
            nanoseconds: AtomicU64::new(0),
        })
    }

    /// The work and the time of the simulations so far.
    #[must_use]
    pub fn throughput(&self) -> Throughput {
        let replicates = self.replicates.load(Ordering::Relaxed);
        Throughput {
            threads: self.workers.threads(),
            compile_seconds: self.compile_seconds,
            replicates,
            simulation_seconds: self.nanoseconds.load(Ordering::Relaxed) as f64 * 1e-9,
            firings: self
                .stochastic
                .then(|| self.firings.load(Ordering::Relaxed)),
            values: replicates * (self.times.len() * self.variables.len()) as u64,
        }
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
        let started = Instant::now();
        let points: Vec<u64> = replicates.clone().collect();
        let (n_times, n_variables) = (self.times.len(), self.variables.len());
        // one batch of the pool of sbmlsim-core: every thread simulates the points it takes
        // on its own engine instance, and a point answers with the table of its replicate,
        // which is not copied before it is appended to the values of the batch
        let columns = n_variables + 1;
        let outcomes = self.workers.map(&points, |instance, point| {
            let result = instance.simulate_prepared_at(&self.prepared, &[], *point)?;
            if result.n_rows != n_times || result.values.len() != n_times * columns {
                return Err(sbmlsim_abi::EngineError::Internal(format!(
                    "{} rows for {n_times} simulation times",
                    result.n_rows
                )));
            }
            // the steps of a stochastic simulation are the firings of its reactions
            let firings = if self.stochastic {
                instance.stats().steps
            } else {
                0
            };
            Ok((result.values, firings))
        });
        let mut values = Vec::with_capacity(points.len() * n_times * n_variables);
        let mut firings = 0;
        for (replicate, outcome) in replicates.zip(outcomes) {
            let (replicate_values, replicate_firings) = outcome.map_err(|e| Error::Replicate {
                replicate,
                message: e.to_string(),
            })?;
            // without the column of the time
            for row in replicate_values.chunks_exact(columns) {
                values.extend_from_slice(&row[1..]);
            }
            firings += replicate_firings;
        }
        self.replicates
            .fetch_add(points.len() as u64, Ordering::Relaxed);
        self.firings.fetch_add(firings, Ordering::Relaxed);
        self.nanoseconds
            .fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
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
