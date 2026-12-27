"""The threads of the package: of the analysis and of the simulations, with no result
depending on them."""

from __future__ import annotations

import os
from collections.abc import Iterator

import numpy as np
import pytest

import efect

TIMES = [0.0, 10.0, 20.0, 30.0, 40.0]


@pytest.fixture
def every_cpu() -> Iterator[None]:
    """Leaves the package on every CPU, as a test finds it."""
    yield
    efect.set_threads(None)


def test_the_threads_are_every_cpu_unless_set(every_cpu: None) -> None:
    assert efect.get_threads() >= 1
    efect.set_threads(3)
    assert efect.get_threads() == 3
    efect.set_threads(None)
    # the pool of every CPU: the CPUs of the process, or what RAYON_NUM_THREADS names
    if "RAYON_NUM_THREADS" not in os.environ:
        assert efect.get_threads() == len(os.sched_getaffinity(0))
    with pytest.raises(ValueError, match="a thread at least"):
        efect.set_threads(0)


def test_a_simulator_without_threads_takes_the_ones_of_the_package(
    sbml: str, every_cpu: None
) -> None:
    efect.set_threads(2)
    assert efect.Simulator(sbml, times=TIMES).throughput["threads"] == 2
    # its own threads are its own
    assert efect.Simulator(sbml, times=TIMES, threads=3).throughput["threads"] == 3
    efect.set_threads(None)
    assert (
        efect.Simulator(sbml, times=TIMES).throughput["threads"] == efect.get_threads()
    )


def test_no_result_depends_on_the_threads(sbml: str, every_cpu: None) -> None:
    reports = []
    errors = []
    for threads in (1, 3, None):
        efect.set_threads(threads)
        simulator = efect.Simulator(sbml, times=TIMES)
        outcome = efect.modeler(simulator)
        assert outcome.accepted
        reports.append(outcome.report.to_json())
        errors.append(efect.test_reproducibility(outcome.sample).errors)
    assert reports[0] == reports[1] == reports[2]
    np.testing.assert_array_equal(errors[0], errors[1])
    np.testing.assert_array_equal(errors[0], errors[2])
