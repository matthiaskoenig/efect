//! The command line, end to end on a model of `examples/`.

use std::path::PathBuf;
use std::process::{Command, Output};

fn efect(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_efect"))
        .args(arguments)
        .output()
        .expect("the command line runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

const MODEL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/immigration_death/model.xml"
);

#[test]
fn a_modeler_writes_a_report_which_a_curator_tests() {
    let directory = scratch("workflow");
    let report = directory.join("report.json");
    let report = report.to_str().unwrap();
    let history = directory.join("tests.json");
    let run = efect(&[
        "modeler",
        MODEL,
        "--end",
        "50",
        "--steps",
        "10",
        "--report",
        report,
        "--history",
        history.to_str().unwrap(),
        "--json",
    ]);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let result: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(result["accepted"], true);
    let size = result["efect_sample_size"].as_u64().unwrap();
    // the work and the time of the run: every replicate of the sample, measured
    let throughput = &result["throughput"];
    assert_eq!(throughput["replicates"].as_u64().unwrap(), size);
    assert_eq!(throughput["values"].as_u64().unwrap(), size * 11);
    assert!(throughput["firings"].as_u64().unwrap() > size);
    assert!(throughput["threads"].as_u64().unwrap() >= 1);
    for seconds in ["compile_seconds", "simulation_seconds", "analysis_seconds"] {
        let seconds = throughput[seconds].as_f64().unwrap();
        assert!(seconds > 0.0 && seconds < result["seconds"].as_f64().unwrap());
    }
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(report).unwrap()).unwrap();
    assert_eq!(written["sampleSize"].as_u64().unwrap() * 2, size);
    assert_eq!(written["variableNames"], serde_json::json!(["X"]));
    let tests: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(history).unwrap()).unwrap();
    assert_eq!(tests.as_array().unwrap().last().unwrap()["accepted"], true);

    let valid = efect(&["validate", report]);
    assert!(valid.status.success());
    assert!(text(&valid.stdout).starts_with("valid: 1 variables at 11 times"));

    let same = efect(&["curator", report, MODEL]);
    assert_eq!(same.status.code(), Some(0), "{}", text(&same.stdout));
    assert!(text(&same.stdout).ends_with("\nreproduced\n"));
    let lines = text(&same.stderr);
    let lines: Vec<&str> = lines.lines().collect();
    assert!(lines[0].starts_with("simulated: "), "{lines:?}");
    assert!(lines[0].contains(" per second on "), "{lines:?}");
    assert!(lines[1].starts_with("firings:   "), "{lines:?}");
    assert!(
        lines[2].starts_with("time:      compile ") && lines[2].contains(", analysis "),
        "{lines:?}"
    );

    // another model is not the reported one: the answer no is the exit code 1
    let other = efect(&["curator", report, MODEL, "--set", "k1=11", "--json"]);
    assert_eq!(other.status.code(), Some(1), "{}", text(&other.stderr));
    let result: serde_json::Value = serde_json::from_slice(&other.stdout).unwrap();
    assert_eq!(result["reproduced"], false);
    assert!(result["p_value"].as_f64().unwrap() < 0.05);

    // the sample of another simulator, as a file
    let sample = directory.join("sample.csv");
    let sample = sample.to_str().unwrap();
    let size = size.to_string();
    let simulated = efect(&[
        "simulate", MODEL, "--end", "50", "--steps", "10", "--seed", "7", "-n", &size, "--sample",
        sample,
    ]);
    assert!(simulated.status.success(), "{}", text(&simulated.stderr));
    let from_file = efect(&["curator", report, "--sample", sample]);
    assert_eq!(
        from_file.status.code(),
        Some(0),
        "{}",
        text(&from_file.stderr)
    );
    let tested = efect(&["test", sample, "--json"]);
    assert_eq!(tested.status.code(), Some(0), "{}", text(&tested.stderr));
    let result: serde_json::Value = serde_json::from_slice(&tested.stdout).unwrap();
    assert_eq!(result["accepted"], true);
    let compared = efect(&["compare", sample, sample]);
    assert_eq!(text(&compared.stdout).trim(), "0");
}

#[test]
fn the_threads_of_a_run_change_no_result() {
    let directory = scratch("threads");
    let mut reports = Vec::new();
    for threads in ["1", "3"] {
        let report = directory.join(format!("report-{threads}.json"));
        let run = efect(&[
            "modeler",
            MODEL,
            "--end",
            "50",
            "--steps",
            "10",
            "--threads",
            threads,
            "--report",
            report.to_str().unwrap(),
            "--json",
        ]);
        assert!(run.status.success(), "{}", text(&run.stderr));
        let result: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
        assert_eq!(result["throughput"]["threads"].to_string(), threads);
        reports.push(std::fs::read(&report).unwrap());
    }
    assert_eq!(reports[0], reports[1]);

    // every command takes the option, before its name or after it: the analysis of a sample
    // runs on as many threads
    let sample = directory.join("sample.csv");
    let sample = sample.to_str().unwrap();
    let simulated = efect(&[
        "--threads",
        "2",
        "simulate",
        MODEL,
        "--end",
        "50",
        "--steps",
        "5",
        "-n",
        "400",
        "--sample",
        sample,
    ]);
    assert!(simulated.status.success(), "{}", text(&simulated.stderr));
    let one = efect(&["test", sample, "--json", "--threads", "1"]);
    let all = efect(&["test", sample, "--json"]);
    assert!(one.status.code().is_some_and(|code| code < 2));
    assert_eq!(text(&one.stdout), text(&all.stdout));

    let none = efect(&["test", sample, "--threads", "0"]);
    assert_eq!(none.status.code(), Some(2));
}

#[test]
fn a_failure_is_the_exit_code_2_with_its_reason() {
    let missing = efect(&["modeler", "no_such_model.xml", "--end", "1"]);
    assert_eq!(missing.status.code(), Some(2));
    assert!(text(&missing.stderr).contains("no_such_model.xml"));
    let no_times = efect(&["modeler", MODEL]);
    assert_eq!(no_times.status.code(), Some(2));
    assert!(text(&no_times.stderr).contains("simulation times"));
    // a sample too small to be reproducible: the answer no
    let directory = scratch("small");
    let sample = directory.join("sample.csv");
    let sample = sample.to_str().unwrap();
    let simulated = efect(&[
        "simulate", MODEL, "--end", "50", "--steps", "5", "-n", "100", "--sample", sample,
    ]);
    assert!(simulated.status.success());
    let tested = efect(&["test", sample]);
    assert_eq!(tested.status.code(), Some(1));
    assert!(text(&tested.stdout).contains("not reproducible"));
}

/// A reversible reaction as one reaction with the net rate `k1 A - k2 B`, from 50 `B`.
const NET_RATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../sim/tests/models/net_rate.xml"
);

#[test]
fn a_negative_propensity_is_an_error_unless_it_is_asked_to_fire_in_reverse() {
    let directory = scratch("net_rate");
    let sample = directory.join("sample.csv");
    let sample = sample.to_str().unwrap();
    let simulate = |arguments: &[&str]| {
        let mut all = vec![
            "simulate", NET_RATE, "--end", "200", "--steps", "2", "-n", "8", "--sample", sample,
        ];
        all.extend_from_slice(arguments);
        efect(&all)
    };
    for arguments in [&[][..], &["--negative-propensity", "error"]] {
        let failed = simulate(arguments);
        assert_eq!(failed.status.code(), Some(2));
        let reason = text(&failed.stderr);
        assert!(
            reason.contains("the propensity of the reaction J is -5"),
            "{reason}"
        );
    }
    let reverse = simulate(&["--negative-propensity", "reverse"]);
    assert!(reverse.status.success(), "{}", text(&reverse.stderr));
    let written = std::fs::read_to_string(sample).unwrap();
    assert!(written.starts_with("replicate,time,A,B\n0,0,0,50\n0,100,25,25\n0,200,25,25\n"));
    // the deterministic method integrates a net rate as it is and ignores the setting
    let deterministic = simulate(&["--method", "deterministic"]);
    assert!(
        deterministic.status.success(),
        "{}",
        text(&deterministic.stderr)
    );
    let unknown = simulate(&["--negative-propensity", "clamp"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(text(&unknown.stderr).contains("possible values: error, reverse"));

    // the modeler and the curator take the setting too: without it a curator of a report of
    // net rates fails as the modeler would have
    let report = directory.join("report.json");
    let report = report.to_str().unwrap();
    let modeler = efect(&[
        "modeler",
        NET_RATE,
        "--end",
        "20",
        "--steps",
        "4",
        "--negative-propensity",
        "reverse",
        "--report",
        report,
    ]);
    assert_eq!(modeler.status.code(), Some(0), "{}", text(&modeler.stderr));
    let curator = efect(&["curator", report, NET_RATE]);
    assert_eq!(curator.status.code(), Some(2));
    assert!(text(&curator.stderr).contains("the propensity of the reaction J"));
    let curator = efect(&[
        "curator",
        report,
        NET_RATE,
        "--negative-propensity",
        "reverse",
    ]);
    assert_eq!(curator.status.code(), Some(0), "{}", text(&curator.stderr));
}

const RATE_EQUATION: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../sim/tests/models/rate_equation.xml"
);

#[test]
fn a_system_size_runs_a_model_of_rate_equations() {
    let directory = scratch("rate_equation");
    let sample = directory.join("sample.csv");
    let sample = sample.to_str().unwrap();
    let simulate = |arguments: &[&str]| {
        let mut all = vec![
            "simulate",
            RATE_EQUATION,
            "--end",
            "100",
            "--steps",
            "2",
            "-n",
            "64",
            "--sample",
            sample,
        ];
        all.extend_from_slice(arguments);
        efect(&all)
    };
    // as it is written the model has half a particle
    let failed = simulate(&[]);
    assert_eq!(failed.status.code(), Some(2));
    let reason = text(&failed.stderr);
    assert!(
        reason.contains("takes the amount of X from 0.5 to -0.5"),
        "{reason}"
    );
    let scaled = simulate(&["--system-size", "10"]);
    assert!(scaled.status.success(), "{}", text(&scaled.stderr));
    // the values are in the units of the model: tenths, from the 0.5 of the start
    let written = std::fs::read_to_string(sample).unwrap();
    assert!(
        written.starts_with("replicate,time,X\n0,0,0.5\n"),
        "{written}"
    );
    for line in written.lines().skip(1) {
        let value: f64 = line.rsplit(',').next().unwrap().parse().unwrap();
        assert!(
            ((value * 10.0) - (value * 10.0).round()).abs() < 1e-9,
            "{line}"
        );
    }
    for size in ["0", "-5", "nan", "inf", "many"] {
        let refused = simulate(&["--system-size", size]);
        assert_eq!(refused.status.code(), Some(2));
        assert!(
            text(&refused.stderr).contains("the system size is a positive and finite number"),
            "{}",
            text(&refused.stderr)
        );
    }

    // the modeler and the curator take the setting too: without it a curator fails as the
    // modeler would have
    let report = directory.join("report.json");
    let report = report.to_str().unwrap();
    let modeler = efect(&[
        "modeler",
        RATE_EQUATION,
        "--end",
        "20",
        "--steps",
        "4",
        "--system-size",
        "10",
        "--report",
        report,
    ]);
    assert_eq!(modeler.status.code(), Some(0), "{}", text(&modeler.stderr));
    let curator = efect(&["curator", report, RATE_EQUATION]);
    assert_eq!(curator.status.code(), Some(2));
    assert!(text(&curator.stderr).contains("takes the amount of X"));
    let curator = efect(&["curator", report, RATE_EQUATION, "--system-size", "10"]);
    assert_eq!(curator.status.code(), Some(0), "{}", text(&curator.stderr));
    // a curator with another system size simulates another process, which the test tells
    let curator = efect(&["curator", report, RATE_EQUATION, "--system-size", "40"]);
    assert_eq!(curator.status.code(), Some(1), "{}", text(&curator.stderr));
}

#[test]
fn the_schedules_of_the_modeler_end_at_an_accepted_size() {
    let directory = scratch("schedules");
    let report = directory.join("report.json");
    let report = report.to_str().unwrap();
    let run = |schedule: &str| -> serde_json::Value {
        let run = efect(&[
            "modeler",
            MODEL,
            "--end",
            "50",
            "--steps",
            "10",
            "--schedule",
            schedule,
            "--report",
            report,
            "--json",
        ]);
        assert!(run.status.success(), "{}", text(&run.stderr));
        serde_json::from_slice(&run.stdout).unwrap()
    };
    // the pilot, which is the default: the pilot sample and the size it predicts
    let pilot = run("pilot");
    let tests = pilot["tests"].as_array().unwrap();
    assert_eq!(tests[0]["size"], 1000);
    assert!(tests.len() <= 3 && pilot["accepted"] == true);
    assert_eq!(pilot["power_law"]["b"], -0.5);
    let doubling = run("doubling");
    let sizes: Vec<u64> = doubling["tests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|test| test["size"].as_u64().unwrap())
        .collect();
    assert_eq!(sizes[..3], [100, 200, 400]);
    assert!(doubling["accepted"] == true && sizes.len() > tests.len());
    // both end near one size: the criterion is the same
    let (a, b) = (
        pilot["efect_sample_size"].as_f64().unwrap(),
        doubling["efect_sample_size"].as_f64().unwrap(),
    );
    assert!((a / b - 1.0).abs() < 0.5, "{a} {b}");
}

#[test]
fn the_tests_of_distribution_functions_write_reports_which_a_curator_tests() {
    let directory = scratch("distribution");
    for (test, hypotheses) in [("ks", 11), ("joint", 65)] {
        let report = directory.join(format!("{test}.json"));
        let report = report.to_str().unwrap();
        let run = efect(&[
            "modeler", MODEL, "--end", "50", "--steps", "10", "--test", test, "--report", report,
            "--json",
        ]);
        assert!(run.status.success(), "{}", text(&run.stderr));
        let result: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
        assert_eq!(result["test"], test);
        assert_eq!(result["hypotheses"], hypotheses);
        let size = result["sample_size"].as_u64().unwrap();
        // ln(2 hypotheses / 0.05) / 0.05^2, made even
        let expected = ((2.0 * hypotheses as f64 / 0.05).ln() / 0.0025).ceil() as u64;
        assert_eq!(size, expected + expected % 2);
        let calibration = result["calibration_size"].as_u64().unwrap();
        assert_eq!(calibration, if test == "joint" { 1000 } else { 0 });
        assert_eq!(
            result["throughput"]["replicates"].as_u64().unwrap(),
            size + calibration
        );
        assert!(result["halves"]["p_value"].as_f64().unwrap() >= 0.05);
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(report).unwrap()).unwrap();
        assert_eq!(written["test"], test);
        assert_eq!(written["version"], 1);
        assert_eq!(written["sampleSize"].as_u64().unwrap(), size);

        let valid = efect(&["validate", report]);
        assert!(valid.status.success());
        assert!(text(&valid.stdout).starts_with(&format!("valid: test {test}, 1 variables")));

        // a curator needs no choice of the test: the report names it
        let same = efect(&["curator", report, MODEL]);
        assert_eq!(same.status.code(), Some(0), "{}", text(&same.stdout));
        assert!(text(&same.stdout).ends_with("\nreproduced\n"));
        assert!(text(&same.stdout).contains("within the tolerance 0.05"));
        let other = efect(&["curator", report, MODEL, "--set", "k1=11", "--json"]);
        assert_eq!(other.status.code(), Some(1), "{}", text(&other.stderr));
        let result: serde_json::Value = serde_json::from_slice(&other.stdout).unwrap();
        assert_eq!(result["test"], test);
        assert_eq!(result["reproduced"], false);
        assert!(result["p_value"].as_f64().unwrap() < 0.05);
        assert!(result["rejected"].as_u64().unwrap() >= 1);
        // a tenth more of the production is far above the tolerance, for certain
        assert_eq!(result["exceeds_tolerance"], true);
        assert_eq!(result["within_tolerance"], false);
        // a p-value far below the six decimals is printed with its power of ten, not as zero
        let other = efect(&["curator", report, MODEL, "--set", "k1=11"]);
        let lines = text(&other.stdout);
        let line = lines.lines().find(|l| l.starts_with("p-value:")).unwrap();
        assert!(
            line.contains("e-") && !line.contains(" 0.000000 "),
            "{line}"
        );
        assert!(lines.contains("above the tolerance 0.05"), "{lines}");
        // a sample which is too small for the tolerance of a report is refused
        let small = directory.join(format!("{test}.small.csv"));
        let small = small.to_str().unwrap();
        let few = efect(&[
            "simulate", MODEL, "--end", "50", "--steps", "10", "-n", "1400", "--sample", small,
        ]);
        assert!(few.status.success(), "{}", text(&few.stderr));
        let refused = efect(&["test", small, "--test", test]);
        assert_eq!(refused.status.code(), Some(2));
        assert!(
            text(&refused.stderr).contains("is below the"),
            "{}",
            text(&refused.stderr)
        );

        // the sample of another simulator, as a file: tested by itself and against the report
        let sample = directory.join(format!("{test}.csv"));
        let sample = sample.to_str().unwrap();
        let count = (size + calibration).to_string();
        let simulated = efect(&[
            "simulate", MODEL, "--end", "50", "--steps", "10", "--seed", "7", "-n", &count,
            "--sample", sample,
        ]);
        assert!(simulated.status.success(), "{}", text(&simulated.stderr));
        let from_file = efect(&["curator", report, "--sample", sample]);
        assert_eq!(
            from_file.status.code(),
            Some(0),
            "{}",
            text(&from_file.stderr)
        );
        let own = directory.join(format!("{test}.own.json"));
        let tested = efect(&[
            "test",
            sample,
            "--test",
            test,
            "--report",
            own.to_str().unwrap(),
            "--json",
        ]);
        assert_eq!(tested.status.code(), Some(0), "{}", text(&tested.stderr));
        let result: serde_json::Value = serde_json::from_slice(&tested.stdout).unwrap();
        assert_eq!(result["accepted"], true);
        assert_eq!(
            result["size"].as_u64().unwrap(),
            if test == "ks" {
                size + calibration
            } else {
                size
            }
        );
        assert!(efect(&["validate", own.to_str().unwrap()]).status.success());
        let compared = efect(&["compare", sample, sample, "--test", test, "--json"]);
        assert!(compared.status.success(), "{}", text(&compared.stderr));
        let result: serde_json::Value = serde_json::from_slice(&compared.stdout).unwrap();
        assert_eq!(result["statistic"], 0.0);
        assert_eq!(result["p_value"], 1.0);
        assert_eq!(result["p_value_method"], "exact");
    }
    // a report of a test which is not known is refused
    let unknown = directory.join("unknown.json");
    std::fs::write(&unknown, r#"{"test": "other"}"#).unwrap();
    let refused = efect(&["validate", unknown.to_str().unwrap()]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(text(&refused.stderr).contains("is not known"));
}

#[test]
fn the_report_of_a_modeler_is_named_after_its_test() {
    let directory = scratch("names");
    for test in ["efect", "ks", "joint"] {
        let name = format!("{test}_report.json");
        let _ = std::fs::remove_file(directory.join(&name));
        let run = Command::new(env!("CARGO_BIN_EXE_efect"))
            .args([
                "modeler", MODEL, "--end", "5", "--steps", "2", "--test", test,
            ])
            .args(["--max-size", "1000", "--calibration", "200"])
            .current_dir(&directory)
            .output()
            .expect("the command line runs");
        // the pilot of the test `efect` is no reproducible sample: its report is written too
        assert!(
            run.status.code().is_some_and(|code| code < 2),
            "{}",
            text(&run.stderr)
        );
        assert!(text(&run.stdout).contains(&format!("report: {name}")) || test == "efect");
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(directory.join(&name)).unwrap()).unwrap();
        // an EFECT report is the one of libSSR, which names no test
        if test == "efect" {
            assert!(written.get("test").is_none());
        } else {
            assert_eq!(written["test"], test);
        }
        let valid = efect(&["validate", directory.join(&name).to_str().unwrap()]);
        assert!(valid.status.success(), "{}", text(&valid.stderr));
    }
}
