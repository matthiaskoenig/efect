//! The command line of EFECT.
//!
//! - `efect modeler` simulates an SBML model until its results are reproducible and writes
//!   the report.
//! - `efect curator` tests whether a model, or a sample of another simulator, reproduces a
//!   report.
//! - `efect simulate` writes a sample of a model.
//! - `efect test` tests a sample for reproducibility.
//! - `efect compare` compares two samples.
//! - `efect validate` checks a report.
//!
//! `--test` chooses how samples are compared: `efect` (the empirical characteristic
//! functions of every cell), `ks` (the empirical distribution functions of every cell) or
//! `joint` (the distribution functions of projections of whole replicates). A report names
//! its test, so a curator needs no choice.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use efect_core::ks::Halves;
use efect_core::{
    CuratorOptions, EcfOptions, EfectReport, JointOptions, JointReport, KsReport, ModelerOptions,
    Report, Sample, SamplingOptions, Schedule, SizeTest, Source, joint, ks, modeler,
    reproducibility,
};
use efect_sim::{Setup, Simulator, Throughput};
use serde_json::json;

#[derive(Parser)]
#[command(
    name = "efect",
    version,
    about = "EFECT: the reproducibility of stochastic simulations"
)]
struct Cli {
    /// The number of threads of the simulations and of the analysis, every CPU by default.
    /// The results do not depend on it.
    #[arg(long, global = true, value_name = "N", value_parser = clap::value_parser!(u64).range(1..))]
    threads: Option<u64>,
    #[command(subcommand)]
    command: Command,
}

/// The threads of `--threads`, not set for every CPU: the simulators take as many as the
/// analysis, which runs on the global pool of rayon.
static THREADS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

#[derive(Subcommand)]
enum Command {
    /// Simulate a model until its results are reproducible and write the EFECT report.
    Modeler(ModelerArgs),
    /// Test whether a model or a sample reproduces an EFECT report.
    Curator(CuratorArgs),
    /// Simulate a sample of a model and write it as comma separated values.
    Simulate(SimulateArgs),
    /// Test a sample for reproducibility.
    Test(TestArgs),
    /// Compare two samples of the same variables and times.
    Compare(CompareArgs),
    /// Check a report of any test.
    Validate {
        /// The report, JSON.
        report: PathBuf,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Method {
    /// The stochastic simulation algorithm of Gillespie.
    Gillespie,
    /// The deterministic integration of a model which draws from distributions.
    Deterministic,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Test {
    /// The empirical characteristic functions of every time and variable (EFECT).
    Efect,
    /// The empirical distribution functions of every time and variable (Kolmogorov and
    /// Smirnov).
    Ks,
    /// The distribution functions of projections of whole replicates: all variables and
    /// times jointly, with their dependence.
    Joint,
}

#[derive(Clone, Copy, ValueEnum)]
enum ScheduleKind {
    /// A pilot sample predicts the size, one test confirms it.
    Pilot,
    /// A first size of 100 doubles, then a fitted power law predicts the size.
    Doubling,
}

/// The options of the tests `ks` and `joint`.
#[derive(Args)]
struct DistributionArgs {
    /// The tolerance of the tests `ks` and `joint`: the largest difference of two
    /// distribution functions, a probability. The sample size follows from it.
    #[arg(long, default_value_t = 0.05, value_name = "EPSILON")]
    ks_tolerance: f64,
    /// The largest number of values of a distribution function of a report of the tests
    /// `ks` and `joint`; 0 stores every function exactly.
    #[arg(long, default_value_t = 200)]
    knots: usize,
    /// The number of directions of the test `joint`.
    #[arg(long, default_value_t = 64)]
    directions: usize,
    /// The number of calibration replicates of the test `joint`: they give the constants
    /// of the standardization and are in no sample.
    #[arg(long, default_value_t = 1000)]
    calibration: usize,
    /// The seed of the directions of the test `joint`.
    #[arg(long, default_value_t = 0)]
    projection_seed: u64,
}

impl DistributionArgs {
    fn joint(&self, alpha: f64, sig_figs: u32) -> JointOptions {
        JointOptions {
            tolerance: self.ks_tolerance,
            alpha,
            knots: self.knots,
            sig_figs,
            directions: self.directions,
            calibration: self.calibration,
            seed: self.projection_seed,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum NegativePropensity {
    /// The run fails, naming the reaction.
    Error,
    /// The reaction fires in its reverse direction with the absolute value of the law as
    /// its propensity: the process of the net rate, which is the one of the reversible
    /// reaction only where one of its directions vanishes.
    Reverse,
}

/// The help of `--negative-propensity`, the same for every command which simulates.
const NEGATIVE_PROPENSITY_HELP: &str = "What a negative kinetic law does with the method of \
Gillespie: `error` fails the run, `reverse` fires the reaction in its reverse direction with \
the absolute value of the law as its propensity. `reverse` runs a model which writes a \
reversible reaction as one net rate. It simulates the process of that net rate, which is not \
the one of the two directions: where the law is forward minus backward mass action the \
firings which cancel are left out, so the noise is smaller, and the two agree only where one \
direction vanishes. A curator uses the setting of the modeler";

/// The help of `--system-size`, the same for every command which simulates.
const SYSTEM_SIZE_HELP: &str = "The system size of the method of Gillespie: the number of \
particles which one unit of the amounts of the model stands for, a positive number. It runs a \
model of rate equations, whose amounts are on the scale of concentrations, as a model of \
particles: an amount x of the model is N * x particles, the propensity of a reaction is N \
times its kinetic law, and a firing changes an amount by the stoichiometry over N. Every \
value stays in the units of the model. The initial amounts must be whole numbers of \
particles. The simulation is the exact one of the particles for kinetic laws of the order 0 \
and 1, and differs from it by terms of the order 1/N for laws of a higher order. Without it \
the amounts of the model are the particles. A curator uses the setting of the modeler";

/// Reads a system size: a positive and finite number.
fn system_size(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(size) if size.is_finite() && size > 0.0 => Ok(size),
        _ => Err("the system size is a positive and finite number".to_string()),
    }
}

#[derive(Args)]
struct SimulationArgs {
    /// The method of the simulation.
    #[arg(long, value_enum, default_value = "gillespie")]
    method: Method,
    /// The seed of the replicates.
    #[arg(long, default_value_t = 0)]
    seed: u64,
    /// A value set before the initialization of the model, `id=value`; repeatable.
    #[arg(long = "set", value_name = "ID=VALUE")]
    values: Vec<String>,
    /// What a negative kinetic law does with the method of Gillespie.
    #[arg(long, value_enum, default_value = "error", long_help = NEGATIVE_PROPENSITY_HELP)]
    negative_propensity: NegativePropensity,
    /// The particles of one unit of the amounts of the model, with the method of Gillespie.
    #[arg(long, value_name = "N", value_parser = system_size, allow_negative_numbers = true, long_help = SYSTEM_SIZE_HELP)]
    system_size: Option<f64>,
}

#[derive(Args)]
struct OutputArgs {
    /// A variable: the id of a species for its amount, `[id]` for its concentration;
    /// repeatable. Every species which changes by default.
    #[arg(long = "variable", short = 'v', value_name = "ID")]
    variables: Vec<String>,
    /// The simulation times, comma separated.
    #[arg(long, value_delimiter = ',', conflicts_with_all = ["end", "steps"])]
    times: Vec<f64>,
    /// The end of the simulation, with `--steps` equal intervals from 0.
    #[arg(long)]
    end: Option<f64>,
    /// The number of intervals to the end.
    #[arg(long, default_value_t = 10)]
    steps: usize,
}

#[derive(Args)]
struct EcfArgs {
    /// The number of evaluations of an ECF.
    #[arg(long, default_value_t = 100)]
    ecf_count: usize,
    /// The number of periods of the domain of an ECF.
    #[arg(long, default_value_t = 5.0)]
    ecf_periods: f64,
    /// The relative change of the mean EFECT error at which its sampling ends.
    #[arg(long, default_value_t = 1e-3)]
    tolerance: f64,
    /// The seed of the halves of the test for reproducibility.
    #[arg(long, default_value_t = 0)]
    sampling_seed: u64,
}

impl EcfArgs {
    fn sampling(&self) -> SamplingOptions {
        SamplingOptions {
            ecf: EcfOptions {
                count: self.ecf_count,
                periods: self.ecf_periods,
            },
            tolerance: self.tolerance,
            seed: self.sampling_seed,
            ..SamplingOptions::default()
        }
    }
}

#[derive(Args)]
struct ModelerArgs {
    /// The model, SBML.
    model: PathBuf,
    #[command(flatten)]
    simulation: SimulationArgs,
    #[command(flatten)]
    output: OutputArgs,
    /// The test of the report.
    #[arg(long, value_enum, default_value = "efect")]
    test: Test,
    #[command(flatten)]
    ecf: EcfArgs,
    #[command(flatten)]
    distribution: DistributionArgs,
    /// The level of the tests `ks` and `joint`: the probability with which two samples of
    /// the model may differ by more than the tolerance.
    #[arg(long, default_value_t = 0.05)]
    alpha: f64,
    /// The threshold of the EFECT convergence point.
    #[arg(long, default_value_t = 0.075)]
    threshold: f64,
    /// The number of standard deviations of the EFECT convergence point.
    #[arg(long, default_value_t = 3.0)]
    deviations: f64,
    /// How the test `efect` finds its sample size.
    #[arg(long, value_enum, default_value = "pilot")]
    schedule: ScheduleKind,
    /// The size of the pilot sample of the schedule `pilot`.
    #[arg(long, default_value_t = 1000)]
    pilot_size: usize,
    /// The margin of the size the schedule `pilot` predicts.
    #[arg(long, default_value_t = modeler::PILOT_MARGIN)]
    margin: f64,
    /// The first size of the sample of the schedule `doubling`.
    #[arg(long, default_value_t = 100)]
    initial_size: usize,
    /// The largest size of the sample.
    #[arg(long, default_value_t = 100_000)]
    max_size: usize,
    /// The significant figures the results are rounded to.
    #[arg(long, default_value_t = 6)]
    sig_figs: u32,
    /// The file of the report, JSON. By default the name of the test with `_report.json`:
    /// `efect_report.json`, `ks_report.json` or `joint_report.json`.
    #[arg(long, short)]
    report: Option<PathBuf>,
    /// A file for the sizes tested, JSON (the test `efect`).
    #[arg(long)]
    history: Option<PathBuf>,
    /// A file for the sample, comma separated values.
    #[arg(long)]
    sample: Option<PathBuf>,
    /// Print the result as JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct CuratorArgs {
    /// The report, JSON.
    report: PathBuf,
    /// The model, SBML, simulated for the variables and times of the report.
    #[arg(required_unless_present = "sample", conflicts_with = "sample")]
    model: Option<PathBuf>,
    /// A sample of another simulator instead of a model, comma separated values: of twice
    /// the reported sample size at least for a report of the test `efect`, of the reported
    /// sample size at least for one of the tests `ks` and `joint`.
    #[arg(long)]
    sample: Option<PathBuf>,
    /// The method of the simulation.
    #[arg(long, value_enum, default_value = "gillespie")]
    method: Method,
    /// The seed of the replicates. A curator who simulates with the tool and the seed of the
    /// modeler repeats the replicates of the modeler, which tests nothing: the default
    /// differs from the one of `efect modeler`.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// A value set before the initialization of the model, `id=value`; repeatable.
    #[arg(long = "set", value_name = "ID=VALUE")]
    values: Vec<String>,
    /// What a negative kinetic law does with the method of Gillespie.
    #[arg(long, value_enum, default_value = "error", long_help = NEGATIVE_PROPENSITY_HELP)]
    negative_propensity: NegativePropensity,
    /// The particles of one unit of the amounts of the model, with the method of Gillespie.
    #[arg(long, value_name = "N", value_parser = system_size, allow_negative_numbers = true, long_help = SYSTEM_SIZE_HELP)]
    system_size: Option<f64>,
    /// The significance level.
    #[arg(long, default_value_t = 0.05)]
    alpha: f64,
    #[command(flatten)]
    ecf: EcfArgs,
    /// Print the result as JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct SimulateArgs {
    /// The model, SBML.
    model: PathBuf,
    #[command(flatten)]
    simulation: SimulationArgs,
    #[command(flatten)]
    output: OutputArgs,
    /// The number of replicates.
    #[arg(long, short = 'n', default_value_t = 1000)]
    size: usize,
    /// The file of the sample, comma separated values.
    #[arg(long, short, default_value = "sample.csv")]
    sample: PathBuf,
}

#[derive(Args)]
struct TestArgs {
    /// The sample, comma separated values with the header `replicate,time,<variables>`.
    sample: PathBuf,
    /// The test.
    #[arg(long, value_enum, default_value = "efect")]
    test: Test,
    #[command(flatten)]
    ecf: EcfArgs,
    #[command(flatten)]
    distribution: DistributionArgs,
    /// The level of the tests `ks` and `joint`.
    #[arg(long, default_value_t = 0.05)]
    alpha: f64,
    /// The threshold of the EFECT convergence point.
    #[arg(long, default_value_t = 0.075)]
    threshold: f64,
    /// The number of standard deviations of the EFECT convergence point.
    #[arg(long, default_value_t = 3.0)]
    deviations: f64,
    /// The significant figures the results are rounded to.
    #[arg(long, default_value_t = 6)]
    sig_figs: u32,
    /// A file for the report of the sample, JSON: of its first half with the test `efect`.
    #[arg(long, short)]
    report: Option<PathBuf>,
    /// Print the result as JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct CompareArgs {
    /// The reference sample, whose standard deviations give the domains of the ECFs.
    reference: PathBuf,
    /// The other sample.
    other: PathBuf,
    /// The test: `efect` prints the EFECT error, `ks` and `joint` their statistic and its
    /// p-value.
    #[arg(long, value_enum, default_value = "efect")]
    test: Test,
    /// The number of directions of the test `joint`.
    #[arg(long, default_value_t = 64)]
    directions: usize,
    /// The seed of the directions of the test `joint`.
    #[arg(long, default_value_t = 0)]
    projection_seed: u64,
    /// Print the result as JSON.
    #[arg(long)]
    json: bool,
    /// The number of evaluations of an ECF.
    #[arg(long, default_value_t = 100)]
    ecf_count: usize,
    /// The number of periods of the domain of an ECF.
    #[arg(long, default_value_t = 5.0)]
    ecf_periods: f64,
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<()> {
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

fn read_sample(path: &Path) -> Result<Sample> {
    Sample::from_csv(&read(path)?).with_context(|| format!("the sample {}", path.display()))
}

fn read_report(path: &Path) -> Result<Report> {
    Report::from_json(&read(path)?).with_context(|| format!("the report {}", path.display()))
}

fn values(pairs: &[String]) -> Result<Vec<(String, f64)>> {
    pairs
        .iter()
        .map(|pair| {
            let (id, value) = pair
                .split_once('=')
                .with_context(|| format!("--set {pair}: expected ID=VALUE"))?;
            let value: f64 = value
                .parse()
                .with_context(|| format!("--set {pair}: {value} is no number"))?;
            Ok((id.to_string(), value))
        })
        .collect()
}

fn method(method: Method) -> efect_sim::Method {
    match method {
        Method::Gillespie => efect_sim::Method::Gillespie,
        Method::Deterministic => efect_sim::Method::Deterministic,
    }
}

fn negative_propensity(setting: NegativePropensity) -> efect_sim::NegativePropensity {
    match setting {
        NegativePropensity::Error => efect_sim::NegativePropensity::Error,
        NegativePropensity::Reverse => efect_sim::NegativePropensity::Reverse,
    }
}

fn setup(simulation: &SimulationArgs, output: &OutputArgs) -> Result<Setup> {
    let times = match (&output.times[..], output.end) {
        ([], Some(end)) => efect_sim::uniform_times(end, output.steps),
        ([], None) => bail!("give the simulation times: --times, or --end with --steps"),
        (times, _) => times.to_vec(),
    };
    Ok(Setup {
        method: method(simulation.method),
        variables: output.variables.clone(),
        times,
        seed: simulation.seed,
        threads: THREADS.get().copied(),
        values: values(&simulation.values)?,
        negative_propensity: negative_propensity(simulation.negative_propensity),
        system_size: simulation.system_size,
    })
}

fn test_row(test: &SizeTest) -> String {
    format!(
        "{:>9}  {:>10.6}  {:>10.6}  {:>10.6}  {:>6}{}",
        test.size,
        test.mean,
        test.stdev,
        test.statistic,
        test.evaluations,
        if test.accepted { "  accepted" } else { "" }
    )
}

/// A count with its digits in groups of three.
fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// The work and the time of a run: what was simulated at which rate, and where the time
/// went. `analysis` is the seconds of the analysis of the sample.
fn throughput_lines(throughput: &Throughput, analysis: f64) -> String {
    let rate = |rate: Option<f64>| {
        rate.map_or(String::new(), |rate| {
            format!(", {} per second", grouped(rate.round() as u64))
        })
    };
    let mut simulated = format!(
        "simulated: {} replicates{} on {} threads, {} values",
        grouped(throughput.replicates),
        rate(throughput.replicates_per_second()),
        throughput.threads,
        grouped(throughput.values),
    );
    if let Some(firings) = throughput.firings {
        simulated.push_str(&format!(
            "\nfirings:   {}{}",
            grouped(firings),
            rate(throughput.firings_per_second())
        ));
    }
    format!(
        "{simulated}\ntime:      compile {:.2} s, simulation {:.2} s, analysis {:.2} s",
        throughput.compile_seconds, throughput.simulation_seconds, analysis
    )
}

/// The work and the time of a run as JSON.
fn throughput_json(throughput: &Throughput, analysis: f64) -> serde_json::Value {
    json!({
        "threads": throughput.threads,
        "replicates": throughput.replicates,
        "values": throughput.values,
        "firings": throughput.firings,
        "replicates_per_second": throughput.replicates_per_second(),
        "firings_per_second": throughput.firings_per_second(),
        "compile_seconds": throughput.compile_seconds,
        "simulation_seconds": throughput.simulation_seconds,
        "analysis_seconds": analysis,
    })
}

const TEST_HEADER: &str = "     size        mean       stdev   statistic   evals";

/// The check on the halves of a sample as a line, and as JSON.
fn halves_line(halves: &Halves, size: usize) -> String {
    let at = match (&halves.variable, halves.time, halves.direction) {
        (Some(variable), Some(time), _) => format!("{variable} at the time {time}"),
        (_, _, Some(direction)) => format!("the direction {direction}"),
        _ => "no hypothesis".to_string(),
    };
    let energy = halves.energy.map_or(String::new(), |energy| {
        format!(", energy distance {energy:.6}")
    });
    format!(
        "halves:    largest difference {:.6} of two halves of {} replicates ({at}), p-value {}{energy}",
        halves.statistic,
        size / 2,
        p_text(halves.p_value)
    )
}

fn halves_json(halves: &Halves) -> serde_json::Value {
    json!({
        "statistic": halves.statistic,
        "time": halves.time,
        "variable": halves.variable,
        "direction": halves.direction,
        "p_value": halves.p_value,
        "energy": halves.energy,
    })
}

/// A p-value of the tests of distribution functions as text: six decimals, the power of ten
/// of one which they would print as zero, and a bound for one below the smallest number.
fn p_text(p: f64) -> String {
    if p == 0.0 {
        "< 1e-300".to_string()
    } else if p < 5e-7 {
        format!("{p:.1e}")
    } else {
        format!("{p:.6}")
    }
}

impl ModelerArgs {
    /// The file of the report: the given one, or the one named after the test.
    fn report_path(&self) -> PathBuf {
        self.report.clone().unwrap_or_else(|| {
            PathBuf::from(match self.test {
                Test::Efect => "efect_report.json",
                Test::Ks => "ks_report.json",
                Test::Joint => "joint_report.json",
            })
        })
    }
}

/// The workflow of a modeler of the tests `ks` and `joint`: the sample of the size which
/// follows from the tolerance, and its report.
fn run_distribution_modeler(args: &ModelerArgs) -> Result<bool> {
    let started = Instant::now();
    let setup = setup(&args.simulation, &args.output)?;
    let mut simulator = Simulator::new(&read(&args.model)?, &setup)?;
    let options = args.distribution.joint(args.alpha, args.sig_figs);
    let mut sample = simulator.sample();
    if !args.json {
        eprintln!(
            "{}: {} variables at {} times",
            args.model.display(),
            simulator.variables().len(),
            simulator.times().len()
        );
    }
    let run = Instant::now();
    // the header of the report, the same fields in both tests
    let (text, size, hypotheses, resolution, halves, calibration) = if args.test == Test::Ks {
        let report = ks::run(&mut simulator, &mut sample, &options.ks())?;
        (
            report.to_json(),
            report.sample_size,
            report.distributions.len(),
            report.resolution,
            report.halves,
            0,
        )
    } else {
        let report = joint::run(&mut simulator, &mut sample, &options)?;
        (
            report.to_json(),
            report.sample_size,
            report.projector().hypotheses(),
            report.resolution,
            report.halves,
            report.calibration_size,
        )
    };
    let throughput = simulator.throughput();
    let analysis = (run.elapsed().as_secs_f64() - throughput.simulation_seconds).max(0.0);
    write(&args.report_path(), &text)?;
    if let Some(path) = &args.sample {
        write(path, &sample.to_csv())?;
    }
    let consistent = halves.p_value >= args.alpha;
    let name = if args.test == Test::Ks { "ks" } else { "joint" };
    if args.json {
        println!(
            "{}",
            json!({
                "test": name,
                "sample_size": size,
                "calibration_size": calibration,
                "tolerance": options.tolerance,
                "alpha": options.alpha,
                "hypotheses": hypotheses,
                "resolution": resolution,
                "halves": halves_json(&halves),
                "halves_consistent": consistent,
                "report": args.report_path(),
                "report_bytes": text.len(),
                "seconds": started.elapsed().as_secs_f64(),
                "throughput": throughput_json(&throughput, analysis),
            })
        );
    } else {
        let calibrated = if calibration > 0 {
            format!(" after {calibration} calibration replicates")
        } else {
            String::new()
        };
        println!(
            "sample size {size}{calibrated}: two samples differ by at most {} in each of {hypotheses} distribution functions with the probability {} at least ({:.1} s)",
            options.tolerance,
            1.0 - options.alpha,
            started.elapsed().as_secs_f64()
        );
        println!("{}", halves_line(&halves, size));
        println!("report: {}", args.report_path().display());
        eprintln!("{}", throughput_lines(&throughput, analysis));
    }
    if !consistent {
        eprintln!(
            "warning: the halves of the sample differ more than halves of independent replicates do at the level {} (p-value {}): check that the replicates are independent",
            args.alpha,
            p_text(halves.p_value)
        );
    }
    Ok(true)
}

fn run_modeler(args: &ModelerArgs) -> Result<bool> {
    if args.test != Test::Efect {
        return run_distribution_modeler(args);
    }
    let started = Instant::now();
    let setup = setup(&args.simulation, &args.output)?;
    let mut simulator = Simulator::new(&read(&args.model)?, &setup)?;
    let options = ModelerOptions {
        sampling: args.ecf.sampling(),
        threshold: args.threshold,
        deviations: args.deviations,
        schedule: match args.schedule {
            ScheduleKind::Pilot => Schedule::Pilot,
            ScheduleKind::Doubling => Schedule::Doubling,
        },
        pilot_size: args.pilot_size,
        margin: args.margin,
        initial_size: args.initial_size,
        max_size: args.max_size,
        sig_figs: args.sig_figs,
        ..ModelerOptions::default()
    };
    let mut sample = simulator.sample();
    if !args.json {
        eprintln!(
            "{}: {} variables at {} times",
            args.model.display(),
            simulator.variables().len(),
            simulator.times().len()
        );
        eprintln!("{TEST_HEADER}");
    }
    let run = Instant::now();
    let outcome = modeler::run(&mut simulator, &mut sample, &options, &mut |test| {
        if !args.json {
            eprintln!("{}", test_row(test));
        }
    })?;
    let throughput = simulator.throughput();
    // what of the workflow is no simulation: the tests of the sizes and the ECFs of the report
    let analysis = (run.elapsed().as_secs_f64() - throughput.simulation_seconds).max(0.0);
    write(&args.report_path(), &outcome.report.to_json())?;
    if let Some(path) = &args.history {
        write(path, &serde_json::to_string_pretty(&outcome.tests)?)?;
    }
    if let Some(path) = &args.sample {
        write(path, &sample.to_csv())?;
    }
    let last = outcome.tests.last().expect("a tested size");
    if args.json {
        println!(
            "{}",
            json!({
                "test": "efect",
                "accepted": outcome.accepted,
                "efect_sample_size": last.size,
                "error_mean": last.mean,
                "error_stdev": last.stdev,
                "statistic": last.statistic,
                "threshold": args.threshold,
                "tests": outcome.tests,
                "power_law": outcome.power_law,
                "report": args.report_path(),
                "seconds": started.elapsed().as_secs_f64(),
                "throughput": throughput_json(&throughput, analysis),
            })
        );
    } else if outcome.accepted {
        println!(
            "reproducible: EFECT sample size {}, EFECT error {:.6} +- {:.6} ({:.1} s)",
            last.size,
            last.mean,
            last.stdev,
            started.elapsed().as_secs_f64()
        );
        println!("report: {}", args.report_path().display());
    }
    if !args.json {
        eprintln!("{}", throughput_lines(&throughput, analysis));
    }
    if !outcome.accepted {
        eprintln!(
            "not reproducible at the largest sample size {}: the statistic {:.6} is not below the threshold {} (the report {} holds the sample of this size)",
            last.size,
            last.statistic,
            args.threshold,
            args.report_path().display()
        );
    }
    Ok(outcome.accepted)
}

/// The sample of a curator: the one of the file, or `size` replicates of the model at the
/// variables and times of the report, with the throughput of their simulation.
fn curator_sample(
    args: &CuratorArgs,
    variables: &[String],
    times: &[f64],
    size: usize,
) -> Result<(Sample, Option<Throughput>)> {
    match (&args.sample, &args.model) {
        (Some(path), _) => Ok((read_sample(path)?, None)),
        (None, Some(model)) => {
            let setup = Setup {
                method: method(args.method),
                variables: variables.to_vec(),
                times: times.to_vec(),
                seed: args.seed,
                threads: THREADS.get().copied(),
                values: values(&args.values)?,
                negative_propensity: negative_propensity(args.negative_propensity),
                system_size: args.system_size,
            };
            let mut simulator = Simulator::new(&read(model)?, &setup)?;
            let mut sample = simulator.sample();
            simulator.extend(&mut sample, size)?;
            Ok((sample, Some(simulator.throughput())))
        }
        (None, None) => unreachable!("clap requires a model or a sample"),
    }
}

fn verdict(reproduced: bool) -> &'static str {
    if reproduced {
        "reproduced"
    } else {
        "not reproduced"
    }
}

/// What a comparison says of the tolerance of its report: the largest difference is `lower`
/// at least and `upper` at most.
fn tolerance_line(lower: f64, upper: f64, tolerance: f64) -> String {
    if upper <= tolerance {
        format!(
            "tolerance: the largest difference is at most {upper:.6}, within the tolerance {tolerance}"
        )
    } else if lower > tolerance {
        format!(
            "tolerance: the largest difference is at least {lower:.6}, above the tolerance {tolerance}"
        )
    } else {
        format!(
            "tolerance: the largest difference is between {lower:.6} and {upper:.6}, which the \
             distribution functions of the report do not resolve against the tolerance {tolerance}"
        )
    }
}

/// The test of a curator against a report of the test `ks`.
fn run_ks_curator(args: &CuratorArgs, report: &KsReport) -> Result<bool> {
    let size = report.sample_size;
    let (sample, throughput) =
        curator_sample(args, &report.variable_names, &report.simulation_times, size)?;
    let started = Instant::now();
    let result = ks::compare(report, &sample, args.alpha)?;
    let analysis = started.elapsed().as_secs_f64();
    if args.json {
        let mut value = serde_json::to_value(&result)?;
        value["test"] = json!("ks");
        value["throughput"] = json!(throughput.map(|t| throughput_json(&t, analysis)));
        println!("{value}");
    } else {
        println!(
            "reported:  test ks, sample size {size}, tolerance {} at the level {}",
            report.tolerance, report.alpha
        );
        println!(
            "compared:  largest difference of the distribution functions {:.6} ({} at the time {})",
            result.statistic, result.variable, result.time
        );
        println!(
            "{}",
            tolerance_line(result.statistic, result.upper, result.tolerance)
        );
        println!(
            "p-value:   {} at the significance level {} ({} of {} cells rejected, Holm)",
            p_text(result.p_value),
            result.alpha,
            result.rejected,
            result.cells.len()
        );
        println!("{}", verdict(result.reproduced));
        if let Some(throughput) = throughput {
            eprintln!("{}", throughput_lines(&throughput, analysis));
        }
    }
    Ok(result.reproduced)
}

/// The test of a curator against a report of the test `joint`.
fn run_joint_curator(args: &CuratorArgs, report: &JointReport) -> Result<bool> {
    let size = report.sample_size;
    let (sample, throughput) =
        curator_sample(args, &report.variable_names, &report.simulation_times, size)?;
    let started = Instant::now();
    let result = joint::compare(report, &sample, args.alpha)?;
    let analysis = started.elapsed().as_secs_f64();
    if args.json {
        let mut value = serde_json::to_value(&result)?;
        value["test"] = json!("joint");
        value["throughput"] = json!(throughput.map(|t| throughput_json(&t, analysis)));
        println!("{value}");
    } else {
        println!(
            "reported:  test joint, sample size {size}, {} directions in {} dimensions, tolerance {} at the level {}",
            report.directions, result.dimension, report.tolerance, report.alpha
        );
        let at = match (
            &result.worst.variable,
            result.worst.time,
            result.worst.direction,
        ) {
            (Some(variable), Some(time), _) => format!("{variable} at the time {time}"),
            (_, _, Some(direction)) => format!("the direction {direction}"),
            _ => "no hypothesis".to_string(),
        };
        println!(
            "compared:  largest difference of the distribution functions {:.6} ({at})",
            result.statistic
        );
        println!(
            "energy:    energy distance {:.6} (between {:.6} and {:.6})",
            result.energy, result.energy_low, result.energy_high
        );
        println!(
            "{}",
            tolerance_line(result.statistic, result.upper, result.tolerance)
        );
        println!(
            "p-value:   {} at the significance level {} ({} of {} hypotheses rejected, Holm)",
            p_text(result.p_value),
            result.alpha,
            result.rejected,
            result.directions.len() + result.constants.len()
        );
        println!("{}", verdict(result.reproduced));
        if let Some(throughput) = throughput {
            eprintln!("{}", throughput_lines(&throughput, analysis));
        }
    }
    Ok(result.reproduced)
}

fn run_curator(args: &CuratorArgs) -> Result<bool> {
    let report = match read_report(&args.report)? {
        Report::Efect(report) => report,
        Report::Ks(report) => return run_ks_curator(args, &report),
        Report::Joint(report) => return run_joint_curator(args, &report),
    };
    let size = 2 * report.sample_size;
    let (sample, throughput) =
        curator_sample(args, &report.variable_names, &report.simulation_times, size)?;
    let options = CuratorOptions {
        sampling: args.ecf.sampling(),
        alpha: args.alpha,
    };
    let started = Instant::now();
    let result = efect_core::compare(&report, &sample, &options)?;
    let analysis = started.elapsed().as_secs_f64();
    if args.json {
        println!(
            "{}",
            json!({
                "test": "efect",
                "reproduced": result.reproduced,
                "error": result.error,
                "p_value": result.p_value,
                "alpha": result.alpha,
                "time": result.time,
                "variable": result.variable,
                "variable_errors": report.variable_names.iter().zip(&result.variable_errors).collect::<Vec<_>>(),
                "sample_size": size,
                "reproducibility": {
                    "mean": result.reproducibility.mean,
                    "stdev": result.reproducibility.stdev,
                    "evaluations": result.reproducibility.errors.len(),
                },
                "reported": {
                    "mean": report.error_metric_mean,
                    "stdev": report.error_metric_stdev,
                    "sample_size": report.sample_size,
                },
                "throughput": throughput.map(|throughput| throughput_json(&throughput, analysis)),
            })
        );
    } else {
        println!(
            "reported:  sample size {}, EFECT error {:.6} +- {:.6}",
            report.sample_size, report.error_metric_mean, report.error_metric_stdev
        );
        println!(
            "curator:   sample size {size}, EFECT error {:.6} +- {:.6} ({} evaluations)",
            result.reproducibility.mean,
            result.reproducibility.stdev,
            result.reproducibility.errors.len()
        );
        println!(
            "compared:  EFECT error {:.6} (largest for {} at the time {})",
            result.error, result.variable, result.time
        );
        println!(
            "p-value:   {:.6} at the significance level {}",
            result.p_value, result.alpha
        );
        println!("{}", verdict(result.reproduced));
        if let Some(throughput) = throughput {
            eprintln!("{}", throughput_lines(&throughput, analysis));
        }
    }
    Ok(result.reproduced)
}

fn run_simulate(args: &SimulateArgs) -> Result<()> {
    let setup = setup(&args.simulation, &args.output)?;
    let mut simulator = Simulator::new(&read(&args.model)?, &setup)?;
    let mut sample = simulator.sample();
    simulator.extend(&mut sample, args.size)?;
    write(&args.sample, &sample.to_csv())?;
    println!("{} replicates: {}", sample.size(), args.sample.display());
    Ok(())
}

/// The test of a sample with the tests `ks` and `joint`: the check on its halves, and its
/// report.
fn run_distribution_test(args: &TestArgs, mut sample: Sample) -> Result<bool> {
    let options = args.distribution.joint(args.alpha, args.sig_figs);
    sample.round(args.sig_figs);
    let (text, size, halves, needed) = if args.test == Test::Ks {
        let report = KsReport::new(&sample, &options.ks())?;
        let needed = options.ks().size(sample.n_cells())?;
        (report.to_json(), report.sample_size, report.halves, needed)
    } else {
        if sample.size() < options.calibration + 2 {
            bail!(
                "the sample has {} replicates: the test joint takes the first {} as its calibration and needs more",
                sample.size(),
                options.calibration
            );
        }
        let report = JointReport::new(
            &sample.subsample(0..options.calibration),
            &sample.subsample(options.calibration..sample.size()),
            &options,
        )?;
        let needed = options.size(&report.projector())?;
        (report.to_json(), report.sample_size, report.halves, needed)
    };
    if let Some(path) = &args.report {
        write(path, &text)?;
    }
    let consistent = halves.p_value >= args.alpha;
    if args.json {
        println!(
            "{}",
            json!({
                "test": if args.test == Test::Ks { "ks" } else { "joint" },
                "size": size,
                "tolerance": options.tolerance,
                "alpha": options.alpha,
                "size_of_the_tolerance": needed,
                "halves": halves_json(&halves),
                "accepted": consistent,
            })
        );
    } else {
        println!(
            "sample size {size}: the tolerance {} at the level {} needs {needed} replicates",
            options.tolerance, options.alpha
        );
        println!("{}", halves_line(&halves, size));
        println!(
            "{}",
            if consistent {
                "the halves agree"
            } else {
                "the halves differ"
            }
        );
    }
    Ok(consistent)
}

fn run_test(args: &TestArgs) -> Result<bool> {
    let mut sample = read_sample(&args.sample)?;
    if args.test != Test::Efect {
        return run_distribution_test(args, sample);
    }
    sample.round(args.sig_figs);
    let sampling = args.ecf.sampling();
    let errors = reproducibility::sample_error(&sample, &sampling)?;
    let statistic = errors.mean + args.deviations * errors.stdev;
    let accepted = statistic < args.threshold;
    if let Some(path) = &args.report {
        let half = sample.subsample(0..sample.size() / 2);
        let report = EfectReport::new(
            &half,
            &sampling.ecf,
            errors.mean,
            errors.stdev,
            args.sig_figs,
        )?;
        write(path, &report.to_json())?;
    }
    if args.json {
        println!(
            "{}",
            json!({
                "test": "efect",
                "size": sample.size(),
                "error_mean": errors.mean,
                "error_stdev": errors.stdev,
                "evaluations": errors.errors.len(),
                "statistic": statistic,
                "threshold": args.threshold,
                "accepted": accepted,
            })
        );
    } else {
        println!(
            "sample size {}: EFECT error {:.6} +- {:.6} ({} evaluations)",
            sample.size(),
            errors.mean,
            errors.stdev,
            errors.errors.len()
        );
        println!(
            "{}: the statistic {statistic:.6} is {} the threshold {}",
            if accepted {
                "reproducible"
            } else {
                "not reproducible"
            },
            if accepted { "below" } else { "not below" },
            args.threshold
        );
    }
    Ok(accepted)
}

fn run_compare(args: &CompareArgs) -> Result<()> {
    let (reference, other) = (read_sample(&args.reference)?, read_sample(&args.other)?);
    match args.test {
        Test::Efect => {
            let options = EcfOptions {
                count: args.ecf_count,
                periods: args.ecf_periods,
            };
            let error = reproducibility::error_of_samples(&reference, &other, &options)?;
            if args.json {
                println!("{}", json!({"test": "efect", "error": error}));
            } else {
                println!("{error}");
            }
        }
        Test::Ks => {
            let result = ks::samples(&reference, &other)?;
            if args.json {
                let mut value = serde_json::to_value(&result)?;
                value["test"] = json!("ks");
                println!("{value}");
            } else {
                println!(
                    "largest difference of the distribution functions {:.6} ({} at the time {})",
                    result.statistic, result.variable, result.time
                );
                println!(
                    "p-value {} ({}, Holm over {} cells)",
                    p_text(result.p_value),
                    p_method(result.p_value_method),
                    result.cells.len()
                );
            }
        }
        Test::Joint => {
            let result = joint::samples(&reference, &other, args.directions, args.projection_seed)?;
            if args.json {
                let mut value = serde_json::to_value(&result)?;
                value["test"] = json!("joint");
                println!("{value}");
            } else {
                println!(
                    "largest difference of the distribution functions {:.6} (the direction {} of {} in {} dimensions)",
                    result.statistic,
                    result.direction,
                    result.directions.len(),
                    result.dimension
                );
                println!("energy distance {:.6}", result.energy);
                println!(
                    "p-value {} ({}, Holm over {} directions)",
                    p_text(result.p_value),
                    p_method(result.p_value_method),
                    result.directions.len()
                );
            }
        }
    }
    Ok(())
}

fn p_method(method: efect_core::edf::PValueMethod) -> &'static str {
    match method {
        efect_core::edf::PValueMethod::Exact => "exact",
        efect_core::edf::PValueMethod::Asymptotic => "asymptotic",
    }
}

fn run_validate(path: &Path) -> Result<bool> {
    match read_report(path)? {
        Report::Efect(report) => println!(
            "valid: {} variables at {} times, sample size {}",
            report.variable_names.len(),
            report.simulation_times.len(),
            report.sample_size
        ),
        Report::Ks(report) => println!(
            "valid: test ks, {} variables at {} times, sample size {}, tolerance {}",
            report.variable_names.len(),
            report.simulation_times.len(),
            report.sample_size,
            report.tolerance
        ),
        Report::Joint(report) => println!(
            "valid: test joint, {} variables at {} times, sample size {}, {} directions, tolerance {}",
            report.variable_names.len(),
            report.simulation_times.len(),
            report.sample_size,
            report.directions,
            report.tolerance
        ),
    }
    Ok(true)
}

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    if let Some(threads) = cli.threads {
        let threads = usize::try_from(threads).unwrap_or(usize::MAX);
        if let Err(error) = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build_global()
        {
            eprintln!("error: {threads} threads: {error}");
            return std::process::ExitCode::from(2);
        }
        THREADS
            .set(threads)
            .expect("the threads are set once, here");
    }
    let outcome = match cli.command {
        Command::Modeler(args) => run_modeler(&args),
        Command::Curator(args) => run_curator(&args),
        Command::Simulate(args) => run_simulate(&args).map(|()| true),
        Command::Test(args) => run_test(&args),
        Command::Compare(args) => run_compare(&args).map(|()| true),
        Command::Validate { report } => run_validate(&report),
    };
    match outcome {
        Ok(true) => std::process::ExitCode::SUCCESS,
        // a test which ran and answers no: not reproduced, not reproducible
        Ok(false) => std::process::ExitCode::from(1),
        Err(error) => {
            eprintln!("error: {error:#}");
            std::process::ExitCode::from(2)
        }
    }
}
