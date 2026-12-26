//! The simulator on the models of `examples/`.

use efect_core::modeler::{self, ModelerOptions};
use efect_core::{CuratorOptions, Source, compare};
use efect_sim::{Method, Setup, Simulator, uniform_times};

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
    // the coinfection model has an event, which the method of Gillespie does not simulate
    let error = Simulator::new(&model("coinfection"), &setup(Method::Gillespie, 18.0, 0))
        .err()
        .expect("a refusal")
        .to_string();
    assert!(error.contains("event"), "{error}");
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
