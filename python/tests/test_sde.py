"""The example `examples/sde`: sde-core as a separate simulator of an external model."""

from __future__ import annotations

import json
import sys
from itertools import accumulate, pairwise
from pathlib import Path

import numpy as np
import pytest

import efect

# sde-core has wheels for Python 3.13 and newer, efect runs on Python 3.12 as well
sde = pytest.importorskip(
    "sde",
    reason="the example examples/sde needs the package sde-core, which needs "
    "Python 3.13 or newer",
)

EXAMPLES = Path(__file__).resolve().parents[2] / "examples"
EXAMPLE = EXAMPLES / "sde"
sys.path[:0] = [str(EXAMPLE), str(EXAMPLES / "external")]
import din2020  # noqa: E402
import din2020_sde  # noqa: E402
from din2020_sde import DT, TIMES, VARIABLES, simulator  # noqa: E402


def trajectories(first: int, size: int, seed: int = 0, **options) -> np.ndarray:
    """The replicates of sde-core itself, of the shape (size, times, variables)."""
    values = sde.simulate_array(
        din2020_sde.MODEL,
        times=TIMES,
        variables=VARIABLES,
        trajectories=size,
        first_trajectory=first,
        seed=seed,
        dt=DT,
        **options,
    )
    return np.asarray(values).transpose(0, 2, 1)


def test_the_replicates_are_the_trajectories_of_sde_core() -> None:
    source = simulator()
    assert source.variables == VARIABLES
    assert np.array_equal(source.times, TIMES)
    whole = trajectories(0, 2500)
    assert np.array_equal(source.replicates(0, 2500), whole)
    assert np.array_equal(whole[:, 0], np.tile([0.9, 0.7, 0.5, 2.1], (2500, 1)))
    # N is the sum of S, I and Q
    assert np.allclose(whole[:, :, :3].sum(axis=2), whole[:, :, 3], rtol=1e-9)


@pytest.mark.parametrize("block", [1, 64, 1000, 4096])
def test_the_replicates_depend_on_no_split_and_no_block(block: int) -> None:
    # a block of one replicate is one call of sde-core per replicate: fewer of them
    size = 300 if block == 1 else 2500
    whole = trajectories(0, size)
    source = efect.ExternalSimulator.indexed(
        lambda first, size, seed: trajectories(first, size, seed),
        variables=VARIABLES,
        times=TIMES,
        block=block,
    )
    for cuts in ([7], [size // 2], [1, 99, 100, size - 1]):
        bounds = [0, *cuts, size]
        parts = [source.replicates(a, b) for a, b in pairwise(bounds)]
        assert np.array_equal(np.concatenate(parts), whole)
    assert np.array_equal(
        source.replicates(size - 100, size), trajectories(size - 100, 100)
    )


def test_the_replicates_depend_on_the_seed_and_not_on_the_threads() -> None:
    one = trajectories(100, 50, threads=1)
    assert np.array_equal(one, trajectories(100, 50, threads=4))
    assert np.array_equal(one, simulator().replicates(100, 150))
    assert not np.array_equal(one[:, 1:], simulator(seed=1).replicates(100, 150)[:, 1:])


def test_a_parameter_of_the_model_is_changed_by_its_id() -> None:
    assert din2020_sde.model() == din2020_sde.MODEL
    assert 'id="beta" name="transmission rate" value="0.6"' in din2020_sde.model(
        beta=0.6
    )
    with pytest.raises(ValueError, match="the model has no parameter rate"):
        din2020_sde.model(rate=1.0)
    same = simulator(beta=0.5).replicates(0, 10)
    assert np.array_equal(same, simulator().replicates(0, 10))
    assert not np.array_equal(same, simulator(beta=0.6).replicates(0, 10))


def test_the_generator_in_numpy_is_the_same_model() -> None:
    numpy = efect.ExternalSimulator(
        din2020.generate, variables=din2020.VARIABLES, times=din2020.TIMES
    )
    assert numpy.variables == VARIABLES
    assert np.array_equal(numpy.times, TIMES)
    for test in ("ks", "joint"):
        result = efect.compare_samples(
            numpy.sample(5000), simulator().sample(5000), test=test
        )
        assert result["p_value"] > 0.05
    # and a curator with the generator in numpy reproduces the report of sde-core
    report = efect.read_report(EXAMPLE / "efect_report.json")
    own = efect.ExternalSimulator(
        din2020.generate, variables=din2020.VARIABLES, times=din2020.TIMES, seed=1
    )
    assert efect.compare(report, own.sample(2 * report.sample_size)).reproduced


def test_the_example_with_every_test_and_schedule() -> None:
    results = json.loads((EXAMPLE / "results.json").read_text())
    changed = results["changed"]
    for test, options in [
        ("efect", {}),
        ("efect", {"schedule": "doubling"}),
        ("ks", {"test": "ks"}),
        ("joint", {"test": "joint"}),
    ]:
        outcome = efect.modeler(simulator(), **options)
        assert outcome.accepted
        report = outcome.report
        factor = 2 if test == "efect" else 1
        size = factor * report.sample_size
        own = efect.compare(report, simulator(seed=1).sample(size))
        other = efect.compare(report, simulator(seed=1, **changed).sample(size))
        assert own.reproduced and own.p_value > 0.05
        assert not other.reproduced and other.p_value < 0.01
        if "schedule" in options:
            assert [t.size for t in outcome.tests][:3] == [100, 200, 400]
            continue
        # the results of the example are the ones of a run. The digits of sde-core may
        # differ between platforms and versions, so the sizes agree within a tenth
        stated = results["tests"][test]
        assert outcome.sample.size == pytest.approx(stated["sample_size"], rel=0.1)
        assert stated["curator"]["reproduced"]
        assert not stated["curator_changed"]["reproduced"]
        published = efect.read_report(EXAMPLE / f"{test}_report.json")
        assert published.sample_size == stated["report_sample_size"]
        assert efect.compare(
            published, simulator(seed=1).sample(factor * published.sample_size)
        ).reproduced


def test_the_efect_error_is_the_one_of_the_publication() -> None:
    results = json.loads((EXAMPLE / "results.json").read_text())
    stated = {entry["size"]: entry for entry in results["errors"]}
    for entry in stated.values():
        assert entry["mean"] == pytest.approx(entry["publication_mean"], rel=0.015)
    steps = simulator(times=np.array(list(accumulate([DT] * 1000, initial=0.0))))
    # one step of sde-core from one time to the next: the values at every 50th time
    # are the ones of the 21 times
    coarse = simulator().replicates(0, 20)
    assert np.allclose(steps.replicates(0, 20)[:, ::50], coarse, rtol=1e-9)
    for size in (100, 500):
        errors = efect.test_reproducibility(steps.sample(2 * size))
        assert errors.mean == pytest.approx(stated[size]["mean"], rel=0.05)
        assert errors.mean == pytest.approx(stated[size]["publication_mean"], rel=0.02)
