//! The command line of EFECT.
//!
//! - `efect modeler` simulates an SBML model until its results are reproducible and writes
//!   the EFECT report.
//! - `efect curator` tests whether a model, or a sample of another simulator, reproduces a
//!   report.
//! - `efect simulate` writes a sample of a model.
//! - `efect test` tests a sample for reproducibility.
//! - `efect compare` gives the EFECT error of two samples.
//! - `efect validate` checks a report.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use efect_core::{
    CuratorOptions, EcfOptions, EfectReport, ModelerOptions, Sample, SamplingOptions, SizeTest,
    Source, modeler, reproducibility,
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
    #[command(subcommand)]
    command: Command,
}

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
    /// The EFECT error of two samples of the same variables and times.
    Compare(CompareArgs),
    /// Check an EFECT report.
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
    /// The number of threads, every CPU by default.
    #[arg(long)]
    threads: Option<usize>,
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
    #[command(flatten)]
    ecf: EcfArgs,
    /// The threshold of the EFECT convergence point.
    #[arg(long, default_value_t = 0.075)]
    threshold: f64,
    /// The number of standard deviations of the EFECT convergence point.
    #[arg(long, default_value_t = 3.0)]
    deviations: f64,
    /// The first size of the sample.
    #[arg(long, default_value_t = 100)]
    initial_size: usize,
    /// The largest size of the sample.
    #[arg(long, default_value_t = 100_000)]
    max_size: usize,
    /// The significant figures the results are rounded to.
    #[arg(long, default_value_t = 6)]
    sig_figs: u32,
    /// The file of the report, JSON.
    #[arg(long, short, default_value = "efect_report.json")]
    report: PathBuf,
    /// A file for the sizes tested, JSON.
    #[arg(long)]
    history: Option<PathBuf>,
    /// A file for the accepted sample, comma separated values.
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
    /// A sample of another simulator instead of a model, comma separated values, of twice
    /// the reported sample size at least.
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
    /// The number of threads, every CPU by default.
    #[arg(long)]
    threads: Option<usize>,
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
    #[command(flatten)]
    ecf: EcfArgs,
    /// The threshold of the EFECT convergence point.
    #[arg(long, default_value_t = 0.075)]
    threshold: f64,
    /// The number of standard deviations of the EFECT convergence point.
    #[arg(long, default_value_t = 3.0)]
    deviations: f64,
    /// The significant figures the results are rounded to.
    #[arg(long, default_value_t = 6)]
    sig_figs: u32,
    /// A file for the report of the first half of the sample, JSON.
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

fn read_report(path: &Path) -> Result<EfectReport> {
    EfectReport::from_json(&read(path)?).with_context(|| format!("the report {}", path.display()))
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
        threads: simulation.threads,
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

fn run_modeler(args: &ModelerArgs) -> Result<bool> {
    let started = Instant::now();
    let setup = setup(&args.simulation, &args.output)?;
    let mut simulator = Simulator::new(&read(&args.model)?, &setup)?;
    let options = ModelerOptions {
        sampling: args.ecf.sampling(),
        threshold: args.threshold,
        deviations: args.deviations,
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
    write(&args.report, &outcome.report.to_json())?;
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
                "accepted": outcome.accepted,
                "efect_sample_size": last.size,
                "error_mean": last.mean,
                "error_stdev": last.stdev,
                "statistic": last.statistic,
                "threshold": args.threshold,
                "tests": outcome.tests,
                "power_law": outcome.power_law,
                "report": args.report,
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
        println!("report: {}", args.report.display());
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
            args.report.display()
        );
    }
    Ok(outcome.accepted)
}

fn run_curator(args: &CuratorArgs) -> Result<bool> {
    let report = read_report(&args.report)?;
    let size = 2 * report.sample_size;
    let mut throughput = None;
    let sample = match (&args.sample, &args.model) {
        (Some(path), _) => read_sample(path)?,
        (None, Some(model)) => {
            let setup = Setup {
                method: method(args.method),
                variables: report.variable_names.clone(),
                times: report.simulation_times.clone(),
                seed: args.seed,
                threads: args.threads,
                values: values(&args.values)?,
                negative_propensity: negative_propensity(args.negative_propensity),
                system_size: args.system_size,
            };
            let mut simulator = Simulator::new(&read(model)?, &setup)?;
            let mut sample = simulator.sample();
            simulator.extend(&mut sample, size)?;
            throughput = Some(simulator.throughput());
            sample
        }
        (None, None) => unreachable!("clap requires a model or a sample"),
    };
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
        println!(
            "{}",
            if result.reproduced {
                "reproduced"
            } else {
                "not reproduced"
            }
        );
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

fn run_test(args: &TestArgs) -> Result<bool> {
    let mut sample = read_sample(&args.sample)?;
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
    let options = EcfOptions {
        count: args.ecf_count,
        periods: args.ecf_periods,
    };
    let error = reproducibility::error_of_samples(
        &read_sample(&args.reference)?,
        &read_sample(&args.other)?,
        &options,
    )?;
    println!("{error}");
    Ok(())
}

fn main() -> std::process::ExitCode {
    let outcome = match Cli::parse().command {
        Command::Modeler(args) => run_modeler(&args),
        Command::Curator(args) => run_curator(&args),
        Command::Simulate(args) => run_simulate(&args).map(|()| true),
        Command::Test(args) => run_test(&args),
        Command::Compare(args) => run_compare(&args).map(|()| true),
        Command::Validate { report } => read_report(&report).map(|report| {
            println!(
                "valid: {} variables at {} times, sample size {}",
                report.variable_names.len(),
                report.simulation_times.len(),
                report.sample_size
            );
            true
        }),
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
