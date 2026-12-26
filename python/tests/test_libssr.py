"""The numbers of efect against the ones of libSSR, the reference implementation.

libSSR is the implementation of the publication (https://github.com/tjsego/libSSR). It
is not a dependency: the tests are skipped where it is not installed.
"""

from __future__ import annotations

import itertools
import json
import os

import numpy as np
import pytest

import efect

# the reference is plain numpy: numba changes its rounding and is no dependency of it
os.environ.setdefault("LIBSSR_NO_NUMBA", "1")
libssr = pytest.importorskip("libssr")

pytestmark = pytest.mark.libssr

VARIABLES = ["S", "X_1"]
TIMES = [0.0, 0.1, 2.5, 1e-05, 1e16]


def cells() -> dict[str, np.ndarray]:
    """Samples of a variable at a time, of the scales and shapes simulations give."""
    rng = np.random.default_rng(42)
    return {
        "normal": rng.normal(size=1000),
        "offset": 1e4 + 300.0 * rng.normal(size=777),
        "small": 1e-9 * rng.lognormal(size=500),
        "counts": rng.poisson(63.2, size=2000).astype(float),
        "bimodal": np.concatenate([rng.normal(-5, 1, 300), rng.normal(40, 3, 200)]),
        "constant": np.full(50, 3.5),
        "two": np.array([1.0, 2.0]),
    }


def trajectories(size: int, seed: int = 0) -> np.ndarray:
    """Values of the shape (size, times, variables) of two variables of other scales."""
    rng = np.random.default_rng(seed)
    values = np.empty((size, len(TIMES), len(VARIABLES)))
    for t in range(len(TIMES)):
        values[:, t, 0] = rng.poisson(5.0 + 20.0 * t, size=size)
        values[:, t, 1] = rng.lognormal(0.1 * t, 0.5, size=size)
    return values


@pytest.mark.parametrize("name", cells())
def test_the_final_value_is_the_one_of_libssr(name: str) -> None:
    values = cells()[name]
    for periods in (1, 3, 5, 12):
        expected = libssr.eval_final(values, periods)
        # the standard deviations differ in the order of their sums
        assert efect.final_value(values, periods) == pytest.approx(expected, rel=1e-13)


@pytest.mark.parametrize("name", cells())
@pytest.mark.parametrize("count", [1, 2, 100, 1000])
def test_the_ecf_is_the_one_of_libssr(name: str, count: int) -> None:
    values = cells()[name]
    final = float(libssr.eval_final(values, 5))
    expected = libssr.ecf(values, libssr.get_eval_info_times(count, final))
    evaluations = efect.ecf(values, final, count)
    assert evaluations.shape == expected.shape == (count, 2)
    np.testing.assert_allclose(evaluations, expected, rtol=0, atol=1e-10)


def test_the_error_of_two_ecfs_is_the_one_of_libssr() -> None:
    samples = list(cells().values())
    for a, b in itertools.combinations(samples, 2):
        final = float(libssr.eval_final(a, 5))
        taus = libssr.get_eval_info_times(100, final)
        ecf_a, ecf_b = libssr.ecf(a, taus), libssr.ecf(b, taus)
        expected = float(libssr.ecf_compare(ecf_a, ecf_b))
        assert efect.ecf_compare(ecf_a, ecf_b) == pytest.approx(expected, rel=1e-15)
        # and from the samples on. The domain of `a` is not the one of the scale of
        # `b`: a phase `x tau` of a double is known to `eps x tau` only, which bounds
        # what two evaluations in doubles agree to (1e-10 for samples of one scale)
        phase = final * max(np.abs(a).max(), np.abs(b).max())
        tolerance = 1e-10 + 2.0 * np.finfo(float).eps * phase
        own = efect.ecf_compare(efect.ecf(a, final), efect.ecf(b, final))
        assert own == pytest.approx(expected, rel=0, abs=tolerance)


def test_the_probability_is_the_one_of_libssr() -> None:
    means = [0.0, 1e-3, 0.02, 0.1, 0.5]
    stdevs = [1e-6, 1e-3, 0.01, 0.07, 0.3]
    errors = [0.0, 1e-4, 0.019, 0.021, 0.1, 0.11, 0.3, 0.75, 1.0, 2.0]
    sizes = [1, 2, 3, 10, 100, 101, 1000, 10_000, 123_456]
    compared = 0
    for mean, stdev, error, n in itertools.product(means, stdevs, errors, sizes):
        if error == mean:
            # libSSR divides by zero for an error at the mean, efect gives 1
            assert efect.p_value(mean, stdev, error, n) == 1.0
            continue
        assert efect.p_value(mean, stdev, error, n) == libssr.pvals(
            mean, stdev, error, n
        )
        compared += 1
    assert compared > 2000
    # the probability of a list of evaluations
    evaluations = np.random.default_rng(1).normal(0.1, 0.01, size=300)
    own = efect.p_value(
        float(evaluations.mean()), float(evaluations.std(ddof=1)), 0.14, 300
    )
    assert own == libssr.pval(evaluations, 0.14)


def test_a_report_of_efect_is_read_by_libssr() -> None:
    sample = efect.Sample.from_array(trajectories(300), VARIABLES, TIMES)
    report = efect.EfectReport.from_sample(
        sample, error_metric_mean=0.04, error_metric_stdev=0.007, sig_figs=8
    )
    read = libssr.EFECTReport.from_json(json.loads(report.to_json()))
    assert read.verify(), read.error_info()
    assert (read.level, read.version) == (report.level, report.version)
    assert read.variable_names == report.variable_names
    np.testing.assert_array_equal(read.simulation_times, report.simulation_times)
    assert read.sample_size == report.sample_size == 300
    assert read.ecf_nval == report.ecf_nval == 100
    np.testing.assert_array_equal(read.ecf_evals, report.ecf_evals)
    np.testing.assert_array_equal(read.ecf_tval, report.ecf_tval)
    assert read.error_metric_mean == report.error_metric_mean == 0.04
    assert read.error_metric_stdev == report.error_metric_stdev == 0.007
    assert read.sig_figs == report.sig_figs == 8


def test_a_report_of_libssr_is_read_by_efect() -> None:
    values = trajectories(300, seed=3)
    by_name = {name: values[:, :, v] for v, name in enumerate(VARIABLES)}
    # the ECFs of libSSR, without its pool of processes
    ecf_evals = np.empty((len(TIMES), len(VARIABLES), 100, 2))
    ecf_tval = np.empty((len(TIMES), len(VARIABLES)))
    for t, (v, name) in itertools.product(range(len(TIMES)), enumerate(VARIABLES)):
        cell = by_name[name][:, t]
        ecf_tval[t, v] = libssr.eval_final(cell, 5)
        taus = libssr.get_eval_info_times(100, ecf_tval[t, v])
        ecf_evals[t, v] = libssr.ecf(cell, taus)
    written = libssr.EFECTReport.create(
        variable_names=VARIABLES,
        simulation_times=np.asarray(TIMES),
        sample_size=300,
        ecf_evals=ecf_evals,
        ecf_tval=ecf_tval,
        ecf_nval=100,
        error_metric_mean=0.05,
        error_metric_stdev=0.01,
        sig_figs=6,
    )
    report = efect.EfectReport.from_json(json.dumps(written.to_json()))
    assert report.variable_names == VARIABLES
    np.testing.assert_array_equal(report.simulation_times, TIMES)
    assert (report.sample_size, report.ecf_nval, report.sig_figs) == (300, 100, 6)
    np.testing.assert_array_equal(report.ecf_evals, ecf_evals)
    np.testing.assert_array_equal(report.ecf_tval, ecf_tval)
    assert (report.error_metric_mean, report.error_metric_stdev) == (0.05, 0.01)
    # the texts of the two tools hold the same report
    assert json.loads(report.to_json()) == json.loads(json.dumps(written.to_json()))
    # and the report of efect of the same sample has the numbers of libSSR
    own = efect.EfectReport.from_sample(
        efect.Sample.from_array(values, VARIABLES, TIMES),
        error_metric_mean=0.05,
        error_metric_stdev=0.01,
    )
    np.testing.assert_allclose(own.ecf_evals, ecf_evals, rtol=0, atol=1e-10)
    np.testing.assert_allclose(own.ecf_tval, ecf_tval, rtol=1e-13)


def libssr_halves_error(values: np.ndarray, indices: np.ndarray) -> float:
    """The EFECT error of libSSR of the halves `indices[:n / 2]` and `indices[n / 2:]`."""
    from libssr import compute

    size, n_times, n_variables = values.shape
    return max(
        compute._test_sampling_impl_shared(
            np.ascontiguousarray(values[:, :, v]), indices, size // 2, n_times, 100, 5
        )
        for v in range(n_variables)
    )


def test_the_error_of_halves_is_the_one_of_libssr() -> None:
    values = trajectories(200, seed=5)
    sample = efect.Sample.from_array(values, VARIABLES, TIMES)
    rng = np.random.default_rng(9)
    for _ in range(25):
        indices = rng.permutation(200)
        expected = libssr_halves_error(values, indices)
        assert efect.halves_error(sample, indices[:100]) == pytest.approx(
            expected, rel=0, abs=1e-10
        )


def test_the_distribution_of_the_error_is_the_one_of_libssr() -> None:
    from libssr import compute

    values = trajectories(200, seed=6)
    sample = efect.Sample.from_array(values, VARIABLES, TIMES)
    own = efect.test_reproducibility(sample, tolerance=0.0, max_evaluations=1000)
    assert len(own) == 1000

    # the halves of libSSR are the shuffles of the global generator of numpy
    state = np.random.get_state()
    np.random.seed(2026)
    try:
        reference = compute._test_sampling_shared_(
            [np.ascontiguousarray(values[:, :, v]) for v in range(len(VARIABLES))],
            np.arange(200),
            1000,
            len(TIMES),
            100,
            5,
        )
    finally:
        np.random.set_state(state)

    # the halves differ, the distributions do not: the means within their standard
    # errors, the standard deviations and the quartiles within their scatter
    standard_error = np.hypot(own.stdev, reference.std()) / np.sqrt(1000)
    assert abs(own.mean - reference.mean()) < 4.0 * standard_error
    assert own.stdev == pytest.approx(reference.std(), rel=0.15)
    quantiles = [0.1, 0.25, 0.5, 0.75, 0.9]
    np.testing.assert_allclose(
        np.quantile(own.errors, quantiles), np.quantile(reference, quantiles), rtol=0.05
    )
