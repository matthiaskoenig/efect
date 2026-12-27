//! The time of every stage of the workflow of a modeler, for examples of `examples/`:
//!
//!     cargo run --release -p efect-sim --example stages -- examples seir bistable
//!
//! The stages are the ones of `efect modeler`, run one after the other with a clock around
//! each: the report is the one of the command line (the benchmark fails if it is not).
//! `--threads n` limits the threads of the simulation and the analysis, `--repeat r` takes
//! the fastest of `r` runs, `--unchecked` measures a change of the analysis which changes the
//! last bits of a report, and `--schedule doubling` measures the schedule of the version
//! 0.1, whose report is not the committed one and is not checked. See `docs/performance.md`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use efect_core::reproducibility::{self, Sampler};
use efect_core::{Modeler, ModelerOptions, Schedule, ecf};
use efect_sim::{Method, Setup, Simulator, uniform_times};
use rayon::prelude::*;

/// The seconds of the stages of one run.
#[derive(Debug, Clone, Copy, Default)]
struct Stages {
    compile: f64,
    simulate: f64,
    bookkeeping: f64,
    halves: f64,
    rows: f64,
    sums: f64,
    fit: f64,
    report: f64,
    write: f64,
}

impl Stages {
    const NAMES: [&str; 9] = [
        "compile the model",
        "simulate the replicates",
        "append and round the sample",
        "draw the halves",
        "evaluate the ECF rows",
        "sum the halves, distances",
        "fit, next size",
        "ECFs of the report",
        "write the report",
    ];

    fn values(&self) -> [f64; 9] {
        [
            self.compile,
            self.simulate,
            self.bookkeeping,
            self.halves,
            self.rows,
            self.sums,
            self.fit,
            self.report,
            self.write,
        ]
    }

    fn total(&self) -> f64 {
        self.values().iter().sum()
    }
}

/// The seconds `run` takes, and its value.
fn timed<T>(seconds: &mut f64, run: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let value = run();
    *seconds += started.elapsed().as_secs_f64();
    value
}

struct Run {
    stages: Stages,
    replicates: usize,
    evaluations: usize,
    cells: usize,
    report: String,
}

fn run(
    sbml: &str,
    setup: &Setup,
    schedule: Schedule,
    directory: &Path,
) -> Result<Run, Box<dyn std::error::Error>> {
    let mut stages = Stages::default();
    let options = ModelerOptions {
        schedule,
        ..ModelerOptions::default()
    };
    let simulator = timed(&mut stages.compile, || Simulator::new(sbml, setup))?;
    let mut sample = simulator.sample();
    let mut modeler = Modeler::new(options)?;
    let mut evaluations = 0;
    while let Some(size) = timed(&mut stages.fit, || modeler.next_size()) {
        let from = sample.size();
        let values = timed(&mut stages.simulate, || {
            simulator.replicates(from as u64..size as u64)
        })?;
        timed(&mut stages.bookkeeping, || {
            sample.push(&values)?;
            sample.round_from(from, options.sig_figs);
            Ok::<(), efect_core::Error>(())
        })?;
        drop(values);
        let mut sampler = Sampler::new(size, &options.sampling)?;
        while let Some(increment) = sampler.next() {
            // the halves and the rows are a part of `increment_errors`: they are repeated
            // here on their own, and the rest of an increment is the sums of the halves
            let mut all = 0.0;
            let errors = timed(&mut all, || {
                reproducibility::increment_errors(&sample, &options.sampling, increment)
            })?;
            let (mut halves, mut rows) = (0.0, 0.0);
            timed(&mut halves, || {
                reproducibility::halves_of(size, &options.sampling, increment)
            });
            timed(&mut rows, || {
                sample.cells().par_iter().for_each(|cell| {
                    let (_, stdev) = ecf::mean_stdev(cell);
                    let last = ecf::final_value(stdev, options.sampling.ecf.periods);
                    std::hint::black_box(ecf::ecf(cell, last, options.sampling.ecf.count));
                });
            });
            stages.halves += halves;
            stages.rows += rows;
            stages.sums += (all - halves - rows).max(0.0);
            sampler.push(&errors)?;
        }
        evaluations += sampler.evaluations();
        modeler.record(sampler.finish()?);
    }
    let report = timed(&mut stages.report, || modeler.report(&sample))?;
    let json = timed(&mut stages.write, || {
        let json = report.to_json();
        std::fs::write(directory.join("efect_report.json"), &json).map(|()| json)
    })?;
    Ok(Run {
        stages,
        replicates: sample.size(),
        evaluations,
        cells: sample.n_cells(),
        report: json,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut threads = None;
    let mut repeat = 3;
    let mut checked = true;
    let mut schedule = Schedule::Pilot;
    let mut positional = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--threads" => threads = Some(args.next().ok_or("--threads n")?.parse()?),
            "--repeat" => repeat = args.next().ok_or("--repeat r")?.parse()?,
            "--unchecked" => checked = false,
            "--schedule" => {
                schedule = match args.next().as_deref() {
                    Some("pilot") => Schedule::Pilot,
                    Some("doubling") => Schedule::Doubling,
                    _ => return Err("--schedule pilot or doubling".into()),
                };
            }
            _ => positional.push(arg),
        }
    }
    let [examples, ids @ ..] = positional.as_slice() else {
        return Err(
            "usage: stages [--threads n] [--repeat r] [--unchecked] [--schedule s] <examples> <id>..."
                .into(),
        );
    };
    let examples = PathBuf::from(examples);
    if let Some(threads) = threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build_global()?;
    }
    let index: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(examples.join("index.json"))?)?;
    let directory = std::env::temp_dir();
    let mut runs = Vec::new();
    for id in ids {
        let example = index["examples"]
            .as_array()
            .and_then(|all| all.iter().find(|e| e["id"] == id.as_str()))
            .ok_or_else(|| format!("no example {id}"))?;
        let setup = Setup {
            method: if example["method"] == "gillespie" {
                Method::Gillespie
            } else {
                Method::Deterministic
            },
            variables: serde_json::from_value(example["variables"].clone())?,
            times: uniform_times(
                example["end"].as_f64().ok_or("end")?,
                example["steps"].as_u64().ok_or("steps")? as usize,
            ),
            seed: example["seed"].as_u64().ok_or("seed")?,
            threads,
            values: Vec::new(),
            ..Setup::default()
        };
        let sbml = std::fs::read_to_string(examples.join(id).join("model.xml"))?;
        let mut best: Option<Run> = None;
        for _ in 0..repeat {
            let run = run(&sbml, &setup, schedule, &directory)?;
            if best
                .as_ref()
                .is_none_or(|best| run.stages.total() < best.stages.total())
            {
                best = Some(run);
            }
        }
        let best = best.ok_or("--repeat 1 at least")?;
        let committed = std::fs::read_to_string(examples.join(id).join("efect_report.json"))?;
        // the committed report is the one of the default schedule
        if checked && schedule == Schedule::Pilot && best.report != committed {
            return Err(format!("the report of {id} is not the one of examples/{id}").into());
        }
        runs.push((id, best));
    }
    std::fs::remove_file(directory.join("efect_report.json"))?;

    print!("| stage [ms] |");
    for (id, _) in &runs {
        print!(" {id} |");
    }
    print!("\n|---|");
    for _ in &runs {
        print!("---:|");
    }
    println!();
    for (i, name) in Stages::NAMES.iter().enumerate() {
        print!("| {name} |");
        for (_, run) in &runs {
            print!(" {:.1} |", 1e3 * run.stages.values()[i]);
        }
        println!();
    }
    print!("| **total** |");
    for (_, run) in &runs {
        print!(" **{:.0}** |", 1e3 * run.stages.total());
    }
    print!("\n| replicates |");
    for (_, run) in &runs {
        print!(" {} |", run.replicates);
    }
    print!("\n| cells (times x variables) |");
    for (_, run) in &runs {
        print!(" {} |", run.cells);
    }
    print!("\n| evaluations of the error |");
    for (_, run) in &runs {
        print!(" {} |", run.evaluations);
    }
    println!();
    Ok(())
}
