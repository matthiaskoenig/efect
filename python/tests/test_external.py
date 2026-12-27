"""The external simulator: replicates of a generator in Python, here of an SDE."""

from __future__ import annotations

import itertools
import json
import sys
from functools import partial
from pathlib import Path

import numpy as np
import pytest

import efect

EXAMPLE = Path(__file__).resolve().parents[2] / "examples" / "external"
sys.path.insert(0, str(EXAMPLE))
import din2020  # noqa: E402

TIMES = np.linspace(0.0, 2.0, 5)


def walk(rng: np.random.Generator, size: int) -> np.ndarray:
    """A random walk of two variables with different steps."""
    steps = rng.normal(size=(size, len(TIMES), 2)) * [1.0, 0.5]
    return np.cumsum(steps, axis=1)


def simulator(generate=walk, **options) -> efect.ExternalSimulator:
    return efect.ExternalSimulator(
        generate, variables=["A", "B"], times=TIMES, **options
    )


def sde(seed: int = 0, **changes: float) -> efect.ExternalSimulator:
    return efect.ExternalSimulator(
        partial(din2020.generate, **changes),
        variables=din2020.VARIABLES,
        times=din2020.TIMES,
        seed=seed,
    )


@pytest.mark.parametrize("block", [1, 7, 100, 1000])
def test_any_split_of_the_requests_gives_the_same_replicates(block: int) -> None:
    whole = simulator(block=block).replicates(0, 2500 if block > 1 else 60)
    size = len(whole)
    rng = np.random.default_rng(block)
    for _ in range(5):
        cuts = np.sort(rng.choice(np.arange(1, size), size=6, replace=False))
        bounds = [0, *cuts.tolist(), size]
        source = simulator(block=block)
        parts = [source.replicates(a, b) for a, b in itertools.pairwise(bounds)]
        assert np.array_equal(np.concatenate(parts), whole)
    # in any order, with repeats, and from the middle on
    source = simulator(block=block)
    assert np.array_equal(source.replicates(size // 2, size), whole[size // 2 :])
    assert np.array_equal(source.replicates(3, size // 2), whole[3 : size // 2])
    assert np.array_equal(source.replicates(3, size // 2), whole[3 : size // 2])
    assert source.replicates(5, 5).shape == (0, len(TIMES), 2)


def test_the_generator_of_a_block_is_the_spawned_seed_sequence() -> None:
    source = simulator(seed=11, block=50)
    for block in (0, 3):
        sequence = np.random.SeedSequence(11, spawn_key=(block,))
        assert np.array_equal(
            source.replicates(50 * block, 50 * (block + 1)),
            walk(np.random.default_rng(sequence), 50),
        )
    child = np.random.SeedSequence(11).spawn(4)[3]
    assert np.array_equal(
        source.replicates(150, 200), walk(np.random.default_rng(child), 50)
    )


def test_seeds_and_blocks_are_different_replicates() -> None:
    values = simulator().replicates(0, 2000)
    assert not np.array_equal(values[:1000], values[1000:])
    assert not np.array_equal(values, simulator(seed=1).replicates(0, 2000))
    # a result is a new array: changing it does not change the next one
    values[:] = 0.0
    assert simulator().replicates(0, 10).any()
    source = simulator()
    first = source.replicates(0, 10)
    first[:] = 0.0
    assert np.array_equal(source.replicates(0, 10), simulator().replicates(0, 10))


def streams(first: int, size: int, seed: int) -> np.ndarray:
    """The random walk with a stream of random numbers per replicate index."""
    values = np.empty((size, len(TIMES), 2))
    for index in range(size):
        rng = np.random.default_rng([seed, first + index])
        values[index] = np.cumsum(rng.normal(size=(len(TIMES), 2)) * [1.0, 0.5], axis=0)
    return values


def indexed(generate=streams, **options) -> efect.ExternalSimulator:
    return efect.ExternalSimulator.indexed(
        generate, variables=["A", "B"], times=TIMES, **options
    )


def test_an_indexed_generator_is_given_the_first_index_and_the_seed() -> None:
    calls = []

    def generate(first: int, size: int, seed: int) -> np.ndarray:
        calls.append((first, size, seed))
        return streams(first, size, seed)

    source = indexed(generate, seed=4, block=100)
    assert isinstance(source, efect.ExternalSimulator)
    values = source.replicates(150, 320)
    assert calls == [(100, 100, 4), (200, 100, 4), (300, 100, 4)]
    assert np.array_equal(values, streams(150, 170, 4))
    # the block generated last is not generated again
    source.replicates(310, 400)
    assert calls[3:] == []
    assert source.throughput["replicates"] == 300


@pytest.mark.parametrize("block", [1, 7, 1000])
def test_the_replicates_of_an_indexed_generator_depend_on_no_split(block: int) -> None:
    whole = streams(0, 300, 2)
    source = indexed(seed=2, block=block)
    assert np.array_equal(source.replicates(0, 300), whole)
    parts = [source.replicates(a, b) for a, b in [(0, 7), (7, 130), (130, 300)]]
    assert np.array_equal(np.concatenate(parts), whole)
    assert np.array_equal(source.replicates(250, 260), whole[250:260])
    assert source.sample(300) == efect.Sample.from_array(whole, ["A", "B"], TIMES)
    assert not np.array_equal(indexed(seed=3).replicates(0, 300), whole)


def test_an_indexed_generator_runs_the_modeler_and_the_curator() -> None:
    for options in ({"threshold": 0.15}, {"test": "ks"}, {"test": "joint"}):
        outcome = indexed().modeler(**options)
        direct = efect.modeler(
            lambda start, stop: streams(start, stop - start, 0),
            variables=["A", "B"],
            times=TIMES,
            **options,
        )
        assert outcome.accepted
        assert outcome.report == direct.report
        report = outcome.report
        size = report.sample_size * (2 if "test" not in options else 1)
        assert efect.compare(report, indexed(seed=1).sample(size)).reproduced


def test_an_indexed_generator_is_checked_as_every_generator() -> None:
    with pytest.raises(TypeError, match=r"a callable \(first, size, seed\)"):
        efect.ExternalSimulator.indexed(None, variables=["A", "B"], times=TIMES)
    with pytest.raises(ValueError, match="the seed -1 is negative"):
        indexed(seed=-1)
    short = indexed(lambda first, size, seed: streams(first, size - 1, seed), block=10)
    with pytest.raises(
        ValueError, match=r"the shape \(9, 5, 2\), expected \(10, 5, 2\)"
    ):
        short.replicates(0, 10)

    def broken(first: int, size: int, seed: int) -> np.ndarray:
        values = streams(first, size, seed)
        values[3, 0, 0] = np.inf
        return values

    message = "the value inf of the variable A at the time 0.0 in the replicate 23"
    with pytest.raises(ValueError, match=message):
        indexed(broken, block=10).replicates(25, 30)
    # the two forms are not mixed up: each is called with its own arguments
    with pytest.raises(TypeError):
        indexed(walk).replicates(0, 1)
    with pytest.raises(TypeError):
        simulator(streams).replicates(0, 1)


def test_the_simulator_describes_itself() -> None:
    source = simulator(seed=3, block=200)
    assert repr(source) == "ExternalSimulator(times=5, variables=['A', 'B'])"
    assert source.variables == ["A", "B"]
    assert np.array_equal(source.times, TIMES)
    assert (source.seed, source.block) == (3, 200)
    assert source.throughput == {
        "replicates": 0,
        "values": 0,
        "simulation_seconds": 0.0,
        "replicates_per_second": None,
    }
    source.replicates(0, 250)
    source.replicates(250, 300)
    throughput = source.throughput
    assert (throughput["replicates"], throughput["values"]) == (400, 4000)
    assert throughput["simulation_seconds"] > 0.0
    assert throughput["replicates_per_second"] == pytest.approx(
        400 / throughput["simulation_seconds"]
    )


def test_the_sample_is_the_one_of_the_array() -> None:
    source = simulator()
    values = source.replicates(0, 1200)
    sample = source.sample(1200)
    assert sample == efect.Sample.from_array(values, ["A", "B"], TIMES)
    assert np.array_equal(sample.values(), values)


@pytest.mark.parametrize(
    "options",
    [
        {"threshold": 0.15},
        {"threshold": 0.15, "schedule": "doubling"},
        {"test": "ks"},
        {"test": "joint", "calibration": 500},
    ],
)
def test_the_modeler_is_the_one_of_the_callable(options: dict) -> None:
    source = simulator()
    outcome = source.modeler(**options)
    direct = efect.modeler(
        simulator().replicates, variables=["A", "B"], times=TIMES, **options
    )
    assert outcome.accepted and direct.accepted
    assert outcome.report == direct.report
    assert outcome.sample == direct.sample
    assert outcome.sample == _rounded(source.sample(outcome.sample.size))
    if "test" not in options:
        errors = efect.test_reproducibility(outcome.sample)
        assert errors.mean == outcome.report.error_metric_mean


def _rounded(sample: efect.Sample, sig_figs: int = 6) -> efect.Sample:
    sample.round(sig_figs)
    return sample


def test_curator_and_compare_samples_take_the_samples() -> None:
    report = simulator().modeler(test="ks").report
    own = simulator(seed=1)
    result = efect.compare(report, own.sample(report.sample_size))
    values = own.replicates(0, report.sample_size)
    direct = efect.compare(report, efect.Sample.from_array(values, ["A", "B"], TIMES))
    assert result.reproduced
    assert result.p_value == direct.p_value
    for test in ("ks", "joint"):
        same = efect.compare_samples(
            simulator().sample(2000), own.sample(2000), test=test
        )
        assert same["p_value"] > 0.05
        shifted = simulator(lambda rng, size: walk(rng, size) + 0.2, seed=1)
        other = efect.compare_samples(
            simulator().sample(2000), shifted.sample(2000), test=test
        )
        assert other["p_value"] < 1e-3


def test_a_generator_of_one_replicate_and_of_whole_numbers() -> None:
    def counts(rng: np.random.Generator, size: int) -> np.ndarray:
        assert size == 1
        return rng.poisson(5.0, size=(1, len(TIMES), 2))

    source = simulator(counts, block=1)
    values = source.replicates(0, 30)
    assert values.dtype == np.float64
    assert np.array_equal(values, np.round(values))
    assert np.array_equal(values[7:9], simulator(counts, block=1).replicates(7, 9))
    # lists and values of true and false are numbers as well
    listed = simulator(lambda rng, size: walk(rng, size).tolist(), block=10)
    assert np.array_equal(
        listed.replicates(0, 10), simulator(block=10).replicates(0, 10)
    )
    states = simulator(lambda rng, size: walk(rng, size) > 0.0, block=10)
    assert set(np.unique(states.replicates(0, 10))) == {0.0, 1.0}


@pytest.mark.parametrize(
    ("result", "message"),
    [
        (np.zeros((99, 5, 2)), r"the shape \(99, 5, 2\), expected \(100, 5, 2\)"),
        (np.zeros((100, 2, 5)), r"the shape \(100, 2, 5\), expected \(100, 5, 2\)"),
        (np.zeros((100, 5)), r"the shape \(100, 5\), expected \(100, 5, 2\)"),
        (np.zeros((100, 5, 2), dtype=complex), "the type complex128, expected real"),
        (np.full((100, 5, 2), "1.0"), "the type <U3, expected real numbers"),
        (np.full((100, 5, 2), None), "the type object, expected real numbers"),
        (None, "the type object, expected real numbers"),
        ([[1.0, 2.0], [3.0]], "returned no array"),
    ],
)
def test_values_which_do_not_fit_are_refused(result: object, message: str) -> None:
    source = simulator(lambda rng, size: result, block=100)
    with pytest.raises(ValueError, match=message):
        source.replicates(0, 10)
    with pytest.raises(ValueError, match=message):
        source.modeler()


@pytest.mark.parametrize("value", [np.nan, np.inf, -np.inf])
def test_a_value_which_is_not_finite_names_its_place(value: float) -> None:
    def generate(rng: np.random.Generator, size: int) -> np.ndarray:
        values = walk(rng, size)
        values[17, 3, 1] = value
        return values

    source = simulator(generate, block=100)
    message = (
        f"the value {value} of the variable B at the time 1.5 in the replicate 117"
    )
    with pytest.raises(ValueError, match=message):
        source.replicates(150, 250)
    message = f"the value {value} of the variable B at the time 1.5 in the replicate 17"
    with pytest.raises(ValueError, match=message):
        source.modeler(test="ks")


def test_a_setup_which_is_not_usable_is_refused() -> None:
    with pytest.raises(TypeError, match=r"the generator is a callable \(rng, size\)"):
        efect.ExternalSimulator(np.zeros((10, 5, 2)), variables=["A", "B"], times=TIMES)
    with pytest.raises(ValueError, match="the seed -1 is negative"):
        simulator(seed=-1)
    with pytest.raises(ValueError, match="the block of 0 replicates is below 1"):
        simulator(block=0)
    with pytest.raises(ValueError):
        efect.ExternalSimulator(walk, variables=["A", "A"], times=TIMES)
    with pytest.raises(ValueError):
        efect.ExternalSimulator(walk, variables=[], times=TIMES)
    with pytest.raises(ValueError):
        efect.ExternalSimulator(walk, variables=["A", "B"], times=[0.0, np.nan])
    with pytest.raises(ValueError, match="the replicates 5 up to 3 are no range"):
        simulator().replicates(5, 3)
    with pytest.raises(ValueError, match="the replicates -1 up to 3 are no range"):
        simulator().replicates(-1, 3)


def test_an_exception_of_the_generator_is_passed_on() -> None:
    def generate(rng: np.random.Generator, size: int) -> np.ndarray:
        raise KeyError("no such parameter")

    with pytest.raises(KeyError, match="no such parameter"):
        simulator(generate).replicates(0, 1)
    with pytest.raises(KeyError, match="no such parameter"):
        simulator(generate).modeler()


def test_the_sde_at_other_times_is_the_same_simulation() -> None:
    rng = np.random.default_rng(5)
    steps = din2020.generate(rng, 20, every=1)
    assert steps.shape == (20, din2020.STEPS + 1, 4)
    assert np.array_equal(
        steps[:, :: din2020.EVERY], din2020.generate(np.random.default_rng(5), 20)
    )
    assert np.array_equal(steps[:, 0], np.tile([0.9, 0.7, 0.5, 2.1], (20, 1)))
    assert np.allclose(steps[:, :, :3].sum(axis=2), steps[:, :, 3], rtol=1e-9)
    # one step of the method of Euler and Maruyama, by hand
    draws = np.random.default_rng(5).standard_normal((20, 3))
    s, i, q, n, dt = 0.9, 0.7, 0.5, 2.1, 0.01
    first = (
        np.array(
            [
                s + (0.3 - 0.5 * s * i / n - 0.2 * s) * dt,
                i + (0.5 * s * i / n - 0.7 * i + 0.2 * q) * dt,
                q + (0.3 * i - 0.5 * q) * dt,
            ]
        )
        + np.sqrt(dt) * np.array([0.5 * s, 0.4 * i, 0.2 * q]) * draws
    )
    assert np.allclose(steps[:, 1, :3], first, rtol=1e-12)


def test_the_sde_with_every_test_and_schedule() -> None:
    results = json.loads((EXAMPLE / "results.json").read_text())
    changed = results["changed"]
    for test, options in [
        ("efect", {}),
        ("efect", {"schedule": "doubling"}),
        ("ks", {"test": "ks"}),
        ("joint", {"test": "joint"}),
    ]:
        outcome = sde().modeler(**options)
        assert outcome.accepted
        report = outcome.report
        factor = 2 if test == "efect" else 1
        size = factor * report.sample_size
        own = efect.compare(report, sde(seed=1).sample(size))
        other = efect.compare(report, sde(seed=1, **changed).sample(size))
        assert own.reproduced and own.p_value > 0.05
        assert not other.reproduced and other.p_value < 0.01
        if "schedule" in options:
            assert [t.size for t in outcome.tests][:3] == [100, 200, 400]
            continue
        # the reports and the results of the example are the ones of this run
        stated = results["tests"][test]
        assert outcome.sample.size == stated["sample_size"]
        assert report.sample_size == stated["report_sample_size"]
        assert own.p_value == pytest.approx(stated["curator"]["p_value"])
        assert other.p_value == pytest.approx(stated["curator_changed"]["p_value"])
        published = efect.read_report(EXAMPLE / f"{test}_report.json")
        assert published.sample_size == report.sample_size
        assert efect.compare(published, sde(seed=1).sample(size)).reproduced


def test_the_efect_error_of_the_sde_is_the_one_of_the_publication() -> None:
    results = json.loads((EXAMPLE / "results.json").read_text())
    stated = {entry["size"]: entry for entry in results["errors"]}
    for entry in stated.values():
        assert entry["mean"] == pytest.approx(entry["publication_mean"], rel=0.01)
    steps = efect.ExternalSimulator(
        partial(din2020.generate, every=1),
        variables=din2020.VARIABLES,
        times=np.arange(din2020.STEPS + 1) * din2020.DT,
    )
    for size in (100, 500):
        errors = efect.test_reproducibility(steps.sample(2 * size))
        assert errors.mean == pytest.approx(stated[size]["mean"])
        assert errors.mean == pytest.approx(stated[size]["publication_mean"], rel=0.01)
