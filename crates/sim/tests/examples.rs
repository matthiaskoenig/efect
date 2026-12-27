//! The simulator on the models of `examples/`.

use efect_core::modeler::{self, ModelerOptions};
use efect_core::{CuratorOptions, Source, compare};
use efect_sim::{Method, NegativePropensity, Setup, Simulator, uniform_times};

fn model(id: &str) -> String {
    let path = format!(
        "{}/../../examples/{id}/model.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn setup(method: Method, end: f64, seed: u64) -> Setup {
    Setup {
        method,
        times: uniform_times(end, 10),
        seed,
        ..Setup::default()
    }
}

#[test]
fn the_replicates_of_gillespie_have_the_distribution_of_the_model() {
    let simulator = Simulator::new(
        &model("immigration_death"),
        &setup(Method::Gillespie, 50.0, 3),
    )
    .unwrap();
    assert_eq!(simulator.variables(), ["X"]);
    let before = simulator.throughput();
    assert_eq!((before.replicates, before.firings), (0, Some(0)));
    assert_eq!(before.replicates_per_second(), None);
    assert!(before.compile_seconds > 0.0 && before.threads >= 1);
    let n = 4000;
    let values = simulator.replicates(0..n).unwrap();
    let times = simulator.times();
    assert_eq!(values.len(), n as usize * times.len());
    // the work of the simulations: a replicate fires about 100 productions and as many
    // losses less the amount which is left
    let throughput = simulator.throughput();
    assert_eq!(throughput.replicates, n);
    assert_eq!(throughput.values, values.len() as u64);
    let firings = throughput.firings.unwrap() as f64 / n as f64;
    assert!((800.0..1100.0).contains(&firings), "{firings}");
    assert!(throughput.simulation_seconds > 0.0);
    let rate = throughput.replicates_per_second().unwrap();
    assert_eq!(rate, n as f64 / throughput.simulation_seconds);
    assert!(throughput.firings_per_second().unwrap() > rate);
    // the amount at the time t has a Poisson distribution of the mean k1/k2 (1 - exp(-k2 t))
    for (t, time) in times.iter().enumerate() {
        let expected = 100.0 * (1.0 - (-0.1 * time).exp());
        let column: Vec<f64> = values.chunks(times.len()).map(|row| row[t]).collect();
        let mean = column.iter().sum::<f64>() / n as f64;
        let variance = column.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        let tolerance = 5.0 * (expected / n as f64).sqrt() + 1e-12;
        assert!(
            (mean - expected).abs() <= tolerance,
            "mean {mean} at {time}"
        );
        assert!(
            (variance - expected).abs() <= 0.15 * expected + 1e-12,
            "variance {variance} at {time}"
        );
    }
}

#[test]
fn a_replicate_depends_on_its_index_and_the_seed_only() {
    let sbml = model("immigration_death");
    let one = Simulator::new(
        &sbml,
        &Setup {
            threads: Some(1),
            ..setup(Method::Gillespie, 50.0, 3)
        },
    )
    .unwrap();
    let many = Simulator::new(
        &sbml,
        &Setup {
            threads: Some(4),
            ..setup(Method::Gillespie, 50.0, 3)
        },
    )
    .unwrap();
    let all = many.replicates(0..64).unwrap();
    assert_eq!(one.replicates(0..64).unwrap(), all);
    // a later range is the same replicates as the range within the whole
    let n = one.times().len();
    assert_eq!(many.replicates(40..50).unwrap(), all[40 * n..50 * n]);
    assert_ne!(all[..n], all[n..2 * n]);
    let other = Simulator::new(&sbml, &setup(Method::Gillespie, 50.0, 4)).unwrap();
    assert_ne!(other.replicates(0..64).unwrap(), all);
}

#[test]
fn a_model_of_distributions_is_reproducible_and_a_changed_model_is_not() {
    let sbml = model("chain_parameter");
    let mut simulator = Simulator::new(&sbml, &setup(Method::Deterministic, 50.0, 0)).unwrap();
    assert_eq!(simulator.variables(), ["S1", "S2", "S3", "S4"]);
    let mut sample = simulator.sample();
    let options = ModelerOptions::default();
    let outcome = modeler::run(&mut simulator, &mut sample, &options, &mut |_| {}).unwrap();
    assert!(outcome.accepted);
    assert_eq!(outcome.report.sample_size * 2, sample.size());

    let curate = |sbml: &str, values: Vec<(String, f64)>| {
        let mut simulator = Simulator::new(
            sbml,
            &Setup {
                values,
                ..setup(Method::Deterministic, 50.0, 1)
            },
        )
        .unwrap();
        let mut sample = simulator.sample();
        simulator
            .extend(&mut sample, 2 * outcome.report.sample_size)
            .unwrap();
        compare(&outcome.report, &sample, &CuratorOptions::default()).unwrap()
    };
    let same = curate(&sbml, vec![]);
    assert!(same.reproduced, "p = {}", same.p_value);
    // the same structure with another rate constant: not the reported distribution
    let other = curate(&sbml, vec![("k2".into(), 0.4)]);
    assert!(!other.reproduced, "p = {}", other.p_value);
    assert!(other.error > same.error);
}

#[test]
fn what_the_engine_refuses_is_an_error_of_the_setup() {
    // a kinetic law of the bistable model reads the time, which the method of Gillespie
    // does not simulate
    let error = Simulator::new(&model("bistable"), &setup(Method::Gillespie, 10.0, 0))
        .err()
        .expect("a refusal")
        .to_string();
    assert!(error.contains("time"), "{error}");
    let error = Simulator::new("<sbml/>", &setup(Method::Gillespie, 1.0, 0))
        .err()
        .expect("a refusal");
    assert!(matches!(error, efect_sim::Error::Model(_)));
    for times in [vec![], vec![1.0, 0.5], vec![-1.0, 0.0]] {
        let setup = Setup {
            times,
            ..Setup::default()
        };
        let error = Simulator::new(&model("immigration_death"), &setup).err();
        assert!(matches!(error, Some(efect_sim::Error::Setup(_))));
    }
}

/// A reversible reaction as one reaction with the net rate `k1 A - k2 B`, from 50 `B`.
const NET_RATE: &str = include_str!("models/net_rate.xml");

#[test]
fn a_negative_propensity_fails_a_replicate_unless_it_fires_in_reverse() {
    let setup = |negative_propensity| Setup {
        times: uniform_times(200.0, 4),
        negative_propensity,
        ..Setup::default()
    };
    assert_eq!(
        Setup::default().negative_propensity,
        NegativePropensity::Error
    );
    // the default: the first replicate fails with the reaction and the setting which runs it
    let strict = Simulator::new(NET_RATE, &setup(NegativePropensity::Error)).unwrap();
    let error = strict.replicates(0..4).unwrap_err();
    assert!(matches!(
        error,
        efect_sim::Error::Replicate { replicate: 0, .. }
    ));
    let error = error.to_string();
    assert!(
        error.contains("the propensity of the reaction J is -5"),
        "{error}"
    );
    assert!(error.contains("negative_propensity"), "{error}");
    // in reverse the net rate carries B to A until the law vanishes: every replicate ends
    // at the equilibrium of the rate equation and stays there, since nothing fires at it
    let reverse = Simulator::new(NET_RATE, &setup(NegativePropensity::Reverse)).unwrap();
    assert_eq!(reverse.variables(), ["A", "B"]);
    let n = 32;
    let values = reverse.replicates(0..n).unwrap();
    for replicate in values.chunks(5 * 2) {
        assert_eq!(replicate[..2], [0.0, 50.0]);
        assert_eq!(replicate[8..], [25.0, 25.0]);
        assert!(replicate.chunks(2).all(|row| row[0] + row[1] == 50.0));
    }
    // 25 firings in reverse per replicate, and no forward one
    assert_eq!(reverse.throughput().firings, Some(25 * n));
}

#[test]
fn a_setup_is_written_without_the_default_of_the_negative_propensity() {
    let setup = Setup {
        times: vec![0.0, 1.0],
        ..Setup::default()
    };
    let text = serde_json::to_string(&setup).unwrap();
    assert!(!text.contains("negative_propensity"), "{text}");
    assert_eq!(serde_json::from_str::<Setup>(&text).unwrap(), setup);
    let reverse = Setup {
        negative_propensity: NegativePropensity::Reverse,
        ..setup
    };
    let text = serde_json::to_string(&reverse).unwrap();
    assert!(
        text.contains(r#""negative_propensity":"reverse""#),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Setup>(&text).unwrap(), reverse);
}

/// A production of the rate 1 and a loss of the rate `0.1 X`, from the amount 0.5: amounts
/// on the scale of concentrations, with the steady state 10.
const RATE_EQUATION: &str = include_str!("models/rate_equation.xml");

#[test]
fn a_system_size_runs_a_model_of_rate_equations_as_a_model_of_particles() {
    let times = vec![0.0, 10.0, 100.0];
    let setup = |system_size| Setup {
        times: times.clone(),
        seed: 2,
        system_size,
        ..Setup::default()
    };
    assert_eq!(Setup::default().system_size, None);
    // as it is written the model has half a particle, which a loss at the amount 0.5 takes below
    // zero: it happens in one of these replicates
    let particles = Simulator::new(RATE_EQUATION, &setup(None)).unwrap();
    let error = particles.replicates(0..64).unwrap_err().to_string();
    assert!(
        error.contains("takes the amount of X from 0.5 to -0.5"),
        "{error}"
    );
    // with 10 particles per unit the 0.5 are 5 particles, and the values stay in the units
    // of the model, as whole numbers of particles
    let omega = 10.0;
    let scaled = Simulator::new(RATE_EQUATION, &setup(Some(omega))).unwrap();
    let n = 4000;
    let values = scaled.replicates(0..n).unwrap();
    assert!(values.chunks(3).all(|row| row[0] == 0.5));
    assert!(
        values
            .iter()
            .all(|x| *x >= 0.0 && (x * omega - (x * omega).round()).abs() < 1e-9)
    );
    // the laws are of the order 0 and 1, so this is the process of the particles: at the
    // time t their number is binomial of the 5 at the start and Poisson of the ones
    // produced, with the mean of the rate equation and a variance which falls with 1/omega
    for (t, time) in times.iter().enumerate().skip(1) {
        let left = (-0.1 * time).exp();
        let mean_expected = 10.0 * (1.0 - left) + 0.5 * left;
        let variance_expected = (10.0 * (1.0 - left) + 0.5 * left * (1.0 - left)) / omega;
        let column: Vec<f64> = values.chunks(3).map(|row| row[t]).collect();
        let mean = column.iter().sum::<f64>() / n as f64;
        let variance = column.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        let tolerance = 5.0 * (variance_expected / n as f64).sqrt();
        assert!(
            (mean - mean_expected).abs() <= tolerance,
            "mean {mean} for {mean_expected} at {time}"
        );
        assert!(
            (variance / variance_expected - 1.0).abs() < 0.15,
            "variance {variance} for {variance_expected} at {time}"
        );
    }
    // the firings grow with the system size: about 2 * omega * 100 of a replicate
    let firings = scaled.throughput().firings.unwrap() as f64 / n as f64;
    assert!((1700.0..2100.0).contains(&firings), "{firings}");
    // the system size 1 is the model as it is written
    let one = Simulator::new(RATE_EQUATION, &setup(Some(1.0))).unwrap();
    assert!(one.replicates(0..64).is_err());
    // the deterministic method ignores the setting
    let ode = |system_size| {
        let setup = Setup {
            method: Method::Deterministic,
            ..setup(system_size)
        };
        let simulator = Simulator::new(RATE_EQUATION, &setup).unwrap();
        simulator.replicates(0..1).unwrap()
    };
    assert_eq!(ode(Some(omega)), ode(None));
}

#[test]
fn a_system_size_is_a_positive_and_finite_number() {
    for size in [0.0, -10.0, f64::NAN, f64::INFINITY] {
        for method in [Method::Gillespie, Method::Deterministic] {
            let setup = Setup {
                method,
                times: vec![0.0, 1.0],
                system_size: Some(size),
                ..Setup::default()
            };
            let error = Simulator::new(RATE_EQUATION, &setup).err().unwrap();
            assert!(matches!(error, efect_sim::Error::Setup(_)), "{error}");
            assert!(error.to_string().contains("the system size"), "{error}");
        }
    }
}

#[test]
fn a_setup_is_written_without_a_system_size_which_is_not_set() {
    let setup = Setup {
        times: vec![0.0, 1.0],
        ..Setup::default()
    };
    let text = serde_json::to_string(&setup).unwrap();
    assert!(!text.contains("system_size"), "{text}");
    assert_eq!(serde_json::from_str::<Setup>(&text).unwrap(), setup);
    let scaled = Setup {
        system_size: Some(100.0),
        ..setup
    };
    let text = serde_json::to_string(&scaled).unwrap();
    assert!(text.contains(r#""system_size":100.0"#), "{text}");
    assert_eq!(serde_json::from_str::<Setup>(&text).unwrap(), scaled);
}

#[test]
fn an_event_executes_in_a_replicate_of_gillespie() {
    // the second dose of the example is an event at the time 12, with an output time
    // right before it and one at it, which holds the state after the event
    let times = vec![0.0, 6.0, 11.999, 12.0, 18.0, 24.0];
    let setup = |method| Setup {
        method,
        times: times.clone(),
        seed: 5,
        ..Setup::default()
    };
    let simulator = Simulator::new(&model("dosing"), &setup(Method::Gillespie)).unwrap();
    assert_eq!(simulator.variables(), ["depot", "central"]);
    let n = 4000;
    let values = simulator.replicates(0..n).unwrap();
    let row = 2 * times.len();
    for replicate in values.chunks(row) {
        assert_eq!(replicate[..2], [100.0, 0.0]);
        // the dose adds 100 molecules to what is left in the depot, and nothing else
        // happens in the thousandth before it but for a rare firing
        let (before, after) = (&replicate[4..6], &replicate[6..8]);
        assert!(after[0] >= 100.0 && after[0] - before[0] >= 99.0 && before[0] <= 20.0);
        assert!(replicate.iter().all(|x| *x >= 0.0 && x.fract() == 0.0));
    }
    // the reactions are of first order, so the means are the solution of the rate equations
    let expected = Simulator::new(&model("dosing"), &setup(Method::Deterministic))
        .unwrap()
        .replicates(0..1)
        .unwrap();
    for (cell, expected) in expected.iter().enumerate() {
        let mean = values.chunks(row).map(|r| r[cell]).sum::<f64>() / n as f64;
        let tolerance = 5.0 * (expected.max(1.0) / n as f64).sqrt();
        assert!(
            (mean - expected).abs() <= tolerance,
            "cell {cell}: {mean} for {expected}"
        );
    }
}
