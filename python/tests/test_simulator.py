from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest

import efect

TIMES = [0.0, 5.0, 10.0, 20.0, 40.0]


@pytest.fixture(scope="module")
def simulator(sbml: str) -> efect.Simulator:
    return efect.Simulator(sbml, times=TIMES)


def test_a_simulator_has_the_species_of_the_model(simulator: efect.Simulator) -> None:
    assert simulator.variables == ["X"]
    assert simulator.times.dtype == np.float64
    np.testing.assert_array_equal(simulator.times, TIMES)
    assert repr(simulator) == "Simulator(times=5, variables=['X'])"


def test_replicates_are_reproducible(simulator: efect.Simulator, sbml: str) -> None:
    values = simulator.replicates(0, 50)
    assert values.shape == (50, 5, 1)
    assert values.dtype == np.float64
    assert simulator.replicates(7, 7).shape == (0, 5, 1)
    # the replicate of an index has the same values in every call
    np.testing.assert_array_equal(simulator.replicates(0, 50), values)
    np.testing.assert_array_equal(simulator.replicates(20, 30), values[20:30])
    # whatever the number of threads, and from another simulator of the same seed
    single = efect.Simulator(sbml, times=TIMES, threads=1)
    np.testing.assert_array_equal(single.replicates(10, 40), values[10:40])
    # the replicates differ from each other and with the seed
    trajectories = {tuple(replicate[:, 0]) for replicate in values}
    assert len(trajectories) == 50
    other = efect.Simulator(sbml, times=TIMES, seed=1)
    assert not np.array_equal(other.replicates(0, 50), values)
    # the model starts without particles, and their number is a whole one
    np.testing.assert_array_equal(values[:, 0, 0], 0.0)
    np.testing.assert_array_equal(values, np.round(values))


def test_the_mean_follows_the_solution(simulator: efect.Simulator) -> None:
    size = 4000
    values = simulator.replicates(0, size)[:, :, 0]
    expected = 100.0 * (1.0 - np.exp(-0.1 * np.array(TIMES)))
    # the number of particles is Poisson: its variance is its mean
    deviation = (values.mean(axis=0) - expected) / np.sqrt(
        np.maximum(expected, 1) / size
    )
    assert np.all(np.abs(deviation) < 4.0), deviation
    np.testing.assert_allclose(values.var(axis=0)[1:], expected[1:], rtol=0.15)


def test_a_sample_of_a_simulator(simulator: efect.Simulator) -> None:
    sample = simulator.sample(30)
    assert sample.size == 30
    assert sample.variables == ["X"]
    np.testing.assert_array_equal(sample.times, TIMES)
    np.testing.assert_array_equal(sample.values(), simulator.replicates(0, 30))
    assert simulator.sample(0).size == 0


def test_the_setup_of_a_simulator(sbml: str, tmp_path: Path) -> None:
    path = tmp_path / "model.xml"
    path.write_text(sbml)
    reference = efect.Simulator(sbml, times=TIMES).replicates(0, 5)
    for model in (path, str(path)):
        values = efect.Simulator(model, times=TIMES).replicates(0, 5)
        np.testing.assert_array_equal(values, reference)

    # a concentration, and a value set before the initialization
    named = efect.Simulator(sbml, times=TIMES, variables=["X", "[X]"])
    assert named.variables == ["X", "[X]"]
    values = named.replicates(0, 5)
    np.testing.assert_array_equal(values[:, :, 0], reference[:, :, 0])
    np.testing.assert_array_equal(values[:, :, 1], reference[:, :, 0])
    slow = efect.Simulator(sbml, times=TIMES, values={"k1": 0.0})
    np.testing.assert_array_equal(slow.replicates(0, 5), 0.0)

    # the deterministic integration has no replicates which differ
    ode = efect.Simulator(sbml, times=TIMES, method="deterministic").replicates(0, 3)
    expected = 100.0 * (1.0 - np.exp(-0.1 * np.array(TIMES)))
    for replicate in ode:
        np.testing.assert_allclose(replicate[:, 0], expected, rtol=1e-4, atol=1e-6)


def test_a_setup_which_is_not_usable_is_refused(sbml: str, tmp_path: Path) -> None:
    with pytest.raises(ValueError, match="neither"):
        efect.Simulator(sbml, times=TIMES, method="tau")  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="no simulation times"):
        efect.Simulator(sbml, times=[])
    with pytest.raises(ValueError, match="ascend"):
        efect.Simulator(sbml, times=[0.0, 2.0, 1.0])
    with pytest.raises(ValueError):
        efect.Simulator("<sbml/>", times=TIMES)
    with pytest.raises(ValueError):
        efect.Simulator(sbml, times=TIMES, variables=["Y"])
    with pytest.raises(OSError, match=r"missing\.xml"):
        efect.Simulator(tmp_path / "missing.xml", times=TIMES)
    with pytest.raises(TypeError):
        efect.Simulator(sbml)  # type: ignore[call-arg]
    simulator = efect.Simulator(sbml, times=TIMES)
    with pytest.raises(ValueError, match="replicates 3 to 2"):
        simulator.replicates(3, 2)


def test_the_modeler_accepts_and_a_curator_reproduces(
    simulator: efect.Simulator, sbml: str
) -> None:
    seen: list[efect.SizeTest] = []
    outcome = efect.modeler(simulator, progress=seen.append)
    assert outcome.accepted
    assert outcome.tests == seen
    size = outcome.sample.size
    assert outcome.tests[-1].size == size
    assert outcome.tests[-1].statistic < 0.075
    np.testing.assert_array_equal(
        outcome.sample.values(), simulator.replicates(0, size)
    )
    report = outcome.report
    assert report.variable_names == ["X"]
    np.testing.assert_array_equal(report.simulation_times, TIMES)
    assert report.sample_size == size // 2

    with pytest.raises(TypeError, match="its own variables and times"):
        efect.modeler(simulator, variables=["X"], times=TIMES)

    # a curator with another seed reproduces the report
    curator = efect.Simulator(sbml, times=TIMES, seed=2026)
    result = efect.compare(report, curator.sample(2 * report.sample_size))
    assert result.reproduced, result
    assert result.p_value >= 0.05

    # one with another rate of the immigration does not
    changed = efect.Simulator(sbml, times=TIMES, seed=2026, values={"k1": 10.5})
    result = efect.compare(report, changed.sample(2 * report.sample_size))
    assert not result.reproduced, result
    assert result.p_value < 0.05
    assert result.variable == "X"


def test_a_simulator_measures_its_throughput(sbml: str) -> None:
    simulator = efect.Simulator(sbml, times=TIMES, threads=2)
    before = simulator.throughput
    assert before["threads"] == 2
    assert before["compile_seconds"] > 0
    assert (before["replicates"], before["firings"], before["values"]) == (0, 0, 0)
    assert before["replicates_per_second"] is None
    assert before["firings_per_second"] is None
    simulator.replicates(0, 200)
    simulator.sample(100)
    after = simulator.throughput
    assert after["replicates"] == 300
    assert after["values"] == 300 * len(TIMES)
    assert after["firings"] > 300
    assert after["simulation_seconds"] > 0
    assert after["replicates_per_second"] == 300 / after["simulation_seconds"]
    assert after["firings_per_second"] == after["firings"] / after["simulation_seconds"]
    # the deterministic method has no firings
    deterministic = efect.Simulator(sbml, times=TIMES, method="deterministic")
    deterministic.replicates(0, 2)
    assert deterministic.throughput["firings"] is None
    assert deterministic.throughput["firings_per_second"] is None


#: A reversible reaction as one reaction with the net rate `k1 A - k2 B`, from 50 `B`.
NET_RATE = Path(__file__).parents[2] / "crates/sim/tests/models/net_rate.xml"


def test_a_negative_propensity_fails_unless_it_fires_in_reverse() -> None:
    times = [0.0, 100.0, 200.0]
    for strict in (
        efect.Simulator(NET_RATE, times=times),
        efect.Simulator(NET_RATE, times=times, negative_propensity="error"),
    ):
        with pytest.raises(
            RuntimeError, match="the propensity of the reaction J is -5"
        ):
            strict.replicates(0, 4)
    # in reverse the net rate carries B to A until the law vanishes, where nothing fires
    reverse = efect.Simulator(NET_RATE, times=times, negative_propensity="reverse")
    values = reverse.replicates(0, 16)
    np.testing.assert_array_equal(values[:, 0], [[0.0, 50.0]] * 16)
    np.testing.assert_array_equal(values[:, 1:], 25.0)
    assert reverse.throughput["firings"] == 16 * 25
    # the deterministic method integrates the net rate and ignores the setting
    for setting in ("error", "reverse"):
        ode = efect.Simulator(
            NET_RATE, times=times, method="deterministic", negative_propensity=setting
        ).replicates(0, 1)
        np.testing.assert_allclose(ode[0, -1], [25.0, 25.0], rtol=1e-6)
    with pytest.raises(ValueError, match='neither "error" nor "reverse"'):
        efect.Simulator(NET_RATE, times=times, negative_propensity="clamp")  # type: ignore[arg-type]


#: A production of the rate 1 and a loss of the rate `0.1 X`, from the amount 0.5.
RATE_EQUATION = Path(__file__).parents[2] / "crates/sim/tests/models/rate_equation.xml"


def test_a_system_size_runs_a_model_of_rate_equations_as_particles() -> None:
    times = [0.0, 100.0]
    # as it is written the model has half a particle, which a loss at the amount 0.5 takes
    # below zero: it happens in one of these replicates
    with pytest.raises(RuntimeError, match=r"takes the amount of X from 0\.5 to -0\.5"):
        efect.Simulator(RATE_EQUATION, times=times).replicates(0, 64)
    # with 10 particles per unit the values stay in the units of the model
    scaled = efect.Simulator(RATE_EQUATION, times=times, system_size=10)
    values = scaled.replicates(0, 4000)[:, :, 0]
    np.testing.assert_array_equal(values[:, 0], 0.5)
    np.testing.assert_allclose(values * 10, np.round(values * 10), atol=1e-9)
    # the particles at the steady state are Poisson of the mean 100: the mean of the
    # amount is 10, and its variance 10 over the system size
    end = values[:, 1]
    assert abs(end.mean() - 10.0) < 5 * np.sqrt(1.0 / 4000)
    assert abs(end.var() / 1.0 - 1.0) < 0.15
    # the deterministic method ignores the setting
    ode = [
        efect.Simulator(
            RATE_EQUATION, times=times, method="deterministic", system_size=size
        ).replicates(0, 1)
        for size in (None, 10.0)
    ]
    np.testing.assert_array_equal(ode[0], ode[1])
    for size in (0, -1.0, float("nan"), float("inf")):
        with pytest.raises(
            ValueError, match="the system size is a positive and finite"
        ):
            efect.Simulator(RATE_EQUATION, times=times, system_size=size)


def test_an_event_executes_in_a_simulation_of_gillespie() -> None:
    # the second dose of the example: 100 molecules into the depot at the time 12
    model = Path(__file__).parents[2] / "examples/dosing/model.xml"
    times = [0.0, 11.999, 12.0, 24.0]
    values = efect.Simulator(model, times=times).replicates(0, 500)
    depot = values[:, :, 0]
    np.testing.assert_array_equal(depot[:, 0], 100.0)
    assert np.all(depot[:, 1] <= 20.0)
    assert np.all(depot[:, 2] >= 100.0)
    np.testing.assert_array_equal(values, np.round(values))
