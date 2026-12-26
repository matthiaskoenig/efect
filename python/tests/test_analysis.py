from __future__ import annotations

import json
import math
from pathlib import Path

import numpy as np
import pytest
from conftest import TIMES, VARIABLES, normal_values

import efect


def direct_ecf(values: np.ndarray, final: float, count: int) -> np.ndarray:
    """The ECF as its definition: a sine and a cosine per value and evaluation."""
    tau = np.linspace(0.0, final, count)
    x = np.outer(tau, values)
    return np.stack([np.cos(x).mean(axis=1), np.sin(x).mean(axis=1)], axis=1)


# --- the ECF -----------------------------------------------------------------------


def test_the_final_value_follows_the_standard_deviation() -> None:
    values = np.array([1.0, 2.0, 4.0, 8.0])
    assert efect.final_value(values) == 2 * math.pi * 5.0 / np.std(values)
    assert efect.final_value(values, periods=3.0) == 2 * math.pi * 3.0 / np.std(values)
    assert efect.final_value([2.0, 2.0, 2.0]) == 1.0
    with pytest.raises(ValueError, match="no values"):
        efect.final_value([])
    with pytest.raises(ValueError, match="not finite"):
        efect.final_value([1.0, np.nan])
    with pytest.raises(ValueError, match="periods"):
        efect.final_value(values, periods=0.0)


def test_the_ecf_agrees_with_its_definition() -> None:
    values = 1e4 + 300.0 * np.random.default_rng(3).normal(size=500)
    for count in (1, 2, 100, 1000):
        final = efect.final_value(values)
        evaluations = efect.ecf(values, count=count)
        assert evaluations.shape == (count, 2)
        assert evaluations.dtype == np.float64
        np.testing.assert_array_equal(evaluations[0], [1.0, 0.0])
        expected = direct_ecf(values, final, count)
        np.testing.assert_allclose(evaluations, expected, rtol=0, atol=1e-11)
    # a final value of the caller, and the periods of the default one
    np.testing.assert_allclose(
        efect.ecf(values, 0.01, 50), direct_ecf(values, 0.01, 50), rtol=0, atol=1e-11
    )
    np.testing.assert_array_equal(
        efect.ecf(values, periods=3.0),
        efect.ecf(values, efect.final_value(values, 3.0)),
    )
    with pytest.raises(ValueError, match="needs an evaluation"):
        efect.ecf(values, count=0)
    with pytest.raises(ValueError, match="no values"):
        efect.ecf([])
    with pytest.raises(ValueError, match="not finite"):
        efect.ecf(values, math.inf)


def test_the_error_of_two_ecfs_is_their_largest_distance() -> None:
    a = np.array([[1.0, 0.0], [0.5, 0.5], [0.0, -1.0]])
    b = np.array([[1.0, 0.0], [0.5, -0.5], [0.3, -0.6]])
    assert efect.ecf_compare(a, a) == 0.0
    assert efect.ecf_compare(a, b) == 1.0
    assert efect.ecf_compare(a.tolist(), b.tolist()) == 1.0
    with pytest.raises(ValueError, match=r"\(count, 2\)"):
        efect.ecf_compare(a, b[:2])
    with pytest.raises(ValueError, match=r"\(count, 2\)"):
        efect.ecf_compare(np.zeros((3, 3)), np.zeros((3, 3)))


# --- the EFECT error ---------------------------------------------------------------


def test_the_error_of_two_samples(sample: efect.Sample, values: np.ndarray) -> None:
    assert efect.efect_error(sample, sample) == 0.0
    other = efect.Sample.from_array(normal_values(400, seed=1), VARIABLES, TIMES)
    error = efect.efect_error(sample, other)
    # the largest distance of the ECFs of the cells, on the domain of the reference
    expected = 0.0
    for t in range(len(TIMES)):
        for v in range(len(VARIABLES)):
            final = efect.final_value(values[:, t, v])
            a = efect.ecf(values[:, t, v], final)
            b = efect.ecf(other.values()[:, t, v], final)
            expected = max(expected, efect.ecf_compare(a, b))
    assert error == expected
    assert 0.0 < error < 0.5
    shifted = efect.Sample.from_array(values + 50.0, VARIABLES, TIMES)
    assert efect.efect_error(sample, shifted) > 1.5

    with pytest.raises(ValueError, match="differ in their variables or their times"):
        efect.efect_error(sample, efect.Sample(["a", "c"], TIMES))
    with pytest.raises(ValueError, match="empty"):
        efect.efect_error(sample, efect.Sample(VARIABLES, TIMES))


def test_the_error_of_two_halves(sample: efect.Sample, values: np.ndarray) -> None:
    half = np.random.default_rng(5).permutation(400)[:200]
    error = efect.halves_error(sample, half)
    rest = np.setdiff1d(np.arange(400), half)
    expected = 0.0
    for t in range(len(TIMES)):
        for v in range(len(VARIABLES)):
            cell = values[:, t, v]
            final = efect.final_value(cell)
            pair = (efect.ecf(cell[half], final), efect.ecf(cell[rest], final))
            expected = max(expected, efect.ecf_compare(*pair))
    assert error == pytest.approx(expected, rel=0, abs=1e-12)
    assert efect.halves_error(sample, half.tolist()) == error
    assert efect.halves_error(sample, rest) == pytest.approx(error, rel=0, abs=1e-12)

    with pytest.raises(ValueError, match="proper subset"):
        efect.halves_error(sample, [])
    with pytest.raises(ValueError, match="proper subset"):
        efect.halves_error(sample, [1, 1])
    with pytest.raises(ValueError, match="proper subset"):
        efect.halves_error(sample, [400])


# --- the test for reproducibility --------------------------------------------------


def test_the_test_for_reproducibility(sample: efect.Sample) -> None:
    errors = efect.test_reproducibility(sample)
    assert errors.size == 400
    assert errors.converged
    assert errors.change < 1e-3
    assert errors.errors.dtype == np.float64
    assert len(errors) == errors.errors.shape[0] >= 200
    assert len(errors) % 100 == 0
    assert errors.mean == pytest.approx(errors.errors.mean(), rel=1e-12)
    assert errors.stdev == pytest.approx(errors.errors.std(), rel=1e-12)
    assert errors.sample_stdev == pytest.approx(errors.errors.std(ddof=1), rel=1e-12)
    assert 0.05 < errors.mean < 0.4
    assert repr(errors).startswith("ErrorSample(size=400, evaluations=")

    # the seed gives the halves
    assert efect.test_reproducibility(sample) == errors
    other = efect.test_reproducibility(sample, seed=1)
    assert other != errors
    assert abs(other.mean - errors.mean) < 0.02


def test_the_sampling_follows_its_options(sample: efect.Sample) -> None:
    errors = efect.test_reproducibility(
        sample, count=20, periods=2.0, increment=7, tolerance=0.0, max_evaluations=30
    )
    assert len(errors) == 35
    assert not errors.converged
    # a larger sample is more reproducible
    large = efect.Sample.from_array(normal_values(3200), VARIABLES, TIMES)
    assert (
        efect.test_reproducibility(large).mean < efect.test_reproducibility(sample).mean
    )

    with pytest.raises(ValueError, match="no two halves"):
        efect.test_reproducibility(sample.subsample(0, 1))
    with pytest.raises(ValueError, match="two evaluations"):
        efect.test_reproducibility(sample, count=1)
    with pytest.raises(ValueError, match="increment"):
        efect.test_reproducibility(sample, increment=0)


def test_a_sample_without_variance_has_no_error() -> None:
    sample = efect.Sample.from_array(np.ones((10, 2, 1)), ["a"], [0.0, 1.0])
    errors = efect.test_reproducibility(sample)
    assert errors.mean == 0.0 and errors.stdev == 0.0
    assert errors.converged


# --- the report --------------------------------------------------------------------


@pytest.fixture
def report(sample: efect.Sample) -> efect.EfectReport:
    return efect.EfectReport.from_sample(
        sample, error_metric_mean=0.05, error_metric_stdev=0.01
    )


def test_the_report_of_a_sample(
    report: efect.EfectReport, sample: efect.Sample, values: np.ndarray
) -> None:
    assert (report.level, report.version) == (efect.EFECT_LEVEL, efect.EFECT_VERSION)
    assert report.variable_names == VARIABLES
    np.testing.assert_array_equal(report.simulation_times, TIMES)
    assert report.sample_size == 400
    assert report.ecf_nval == 100
    assert report.ecf_evals.shape == (3, 2, 100, 2)
    assert report.ecf_tval.shape == (3, 2)
    assert (report.error_metric_mean, report.error_metric_stdev) == (0.05, 0.01)
    assert report.sig_figs == 6
    for t in range(3):
        for v in range(2):
            cell = values[:, t, v]
            assert report.ecf_tval[t, v] == efect.final_value(cell)
            np.testing.assert_array_equal(report.ecf_evals[t, v], efect.ecf(cell))
    assert repr(report).startswith("EfectReport(sample_size=400, times=3, variables=[")

    small = efect.EfectReport.from_sample(
        sample,
        error_metric_mean=0.0,
        error_metric_stdev=0.0,
        count=10,
        periods=3.0,
        sig_figs=4,
    )
    assert small.ecf_evals.shape == (3, 2, 10, 2)
    assert small.sig_figs == 4
    assert small.ecf_tval[0, 0] == efect.final_value(values[:, 0, 0], 3.0)

    with pytest.raises(ValueError, match="empty sample"):
        efect.EfectReport.from_sample(
            efect.Sample(VARIABLES, TIMES),
            error_metric_mean=0.0,
            error_metric_stdev=0.0,
        )
    with pytest.raises(ValueError, match="mean is negative"):
        efect.EfectReport.from_sample(
            sample, error_metric_mean=-1.0, error_metric_stdev=0.0
        )


def test_a_report_survives_its_json(report: efect.EfectReport, tmp_path: Path) -> None:
    text = report.to_json()
    data = json.loads(text)
    assert data["variableNames"] == VARIABLES
    assert data["sampleSize"] == 400
    assert set(data["ecfEvaluations"]) == {"0.0", "1.0", "2.5"}
    assert len(data["ecfEvaluations"]["2.5"]["b"]) == 200
    assert efect.EfectReport.from_json(text) == report
    # the doubles are read back to the bit
    again = efect.EfectReport.from_json(text)
    np.testing.assert_array_equal(again.ecf_evals, report.ecf_evals)
    np.testing.assert_array_equal(again.ecf_tval, report.ecf_tval)

    path = tmp_path / "report.json"
    report.write(path)
    assert path.read_text() == text
    assert efect.EfectReport.read(path) == report
    assert efect.EfectReport.read(str(path)) == report

    with pytest.raises(ValueError, match="no JSON"):
        efect.EfectReport.from_json("{")
    with pytest.raises(ValueError, match="sampleSize is missing"):
        del data["sampleSize"]
        efect.EfectReport.from_json(json.dumps(data))
    with pytest.raises(OSError, match=r"missing\.json"):
        efect.EfectReport.read(tmp_path / "missing.json")


def test_a_report_of_its_fields(report: efect.EfectReport) -> None:
    def build(**changes: object) -> efect.EfectReport:
        fields: dict = {
            "variable_names": report.variable_names,
            "simulation_times": report.simulation_times,
            "sample_size": report.sample_size,
            "ecf_evals": report.ecf_evals,
            "ecf_tval": report.ecf_tval,
            "error_metric_mean": report.error_metric_mean,
            "error_metric_stdev": report.error_metric_stdev,
            "sig_figs": report.sig_figs,
        }
        return efect.EfectReport(**(fields | changes))

    assert build() == report
    assert build(level=1) != report
    assert build(level=1).level == 1
    with pytest.raises(ValueError, match=r"\(times, variables, evaluations, 2\)"):
        build(ecf_evals=report.ecf_evals[:2])
    with pytest.raises(ValueError, match=r"\(times, variables\)"):
        build(ecf_tval=report.ecf_tval.T)
    with pytest.raises(ValueError, match="sample size is not positive"):
        build(sample_size=0)
    with pytest.raises(ValueError, match="repeated"):
        build(variable_names=["a", "a"])


# --- the test of a curator ---------------------------------------------------------


def test_the_probability_of_an_error() -> None:
    assert efect.p_value(0.1, 0.01, 0.05, 100) == 1.0
    assert efect.p_value(0.1, 0.01, 0.1, 100) == 1.0
    assert efect.p_value(0.1, 0.0, 0.1, 100) == 1.0
    # the bound of Chebyshev for an unknown mean and variance
    n, mean, stdev, error = 100, 0.1, 0.01, 0.2
    lambda2 = (error - mean) ** 2 / ((n + 1) / n * stdev**2)
    expected = math.floor((n + 1) / n * ((n - 1) / lambda2 + 1)) / (n + 1)
    assert efect.p_value(mean, stdev, error, n) == expected
    assert expected == 2 / 101
    assert efect.p_value(0.1, 0.01, 10.0, 100) == 1 / 101


def modeler_report(size: int = 800, seed: int = 0) -> efect.EfectReport:
    """The report a modeler writes of a sample of `size` replicates."""
    sample = efect.Sample.from_array(normal_values(size, seed), VARIABLES, TIMES)
    sample.round(6)
    errors = efect.test_reproducibility(sample)
    return efect.EfectReport.from_sample(
        sample.subsample(0, size // 2),
        error_metric_mean=errors.mean,
        error_metric_stdev=errors.stdev,
    )


def test_an_independent_sample_reproduces_a_report() -> None:
    report = modeler_report()
    own = efect.Sample.from_array(normal_values(900, seed=7), VARIABLES, TIMES)
    result = efect.compare(report, own)
    assert result.reproduced
    assert result.p_value >= result.alpha == 0.05
    assert 0.0 < result.error < 0.3
    assert result.variable in VARIABLES and result.time in TIMES
    assert result.variable_errors.shape == (2,)
    assert result.variable_errors.max() == result.error
    assert result.variable_errors[VARIABLES.index(result.variable)] == result.error
    # the test for reproducibility is the one of the first replicates, rounded
    assert result.reproducibility.size == 800
    head = own.subsample(0, 800)
    head.round(6)
    assert result.reproducibility == efect.test_reproducibility(head)
    assert result.p_value == efect.p_value(
        result.reproducibility.mean,
        result.reproducibility.sample_stdev,
        result.error,
        len(result.reproducibility),
    )
    assert repr(result).startswith("Comparison(error=")

    # the variables and the times of the report are found in a sample of more
    wide = np.concatenate([own.values(), np.zeros((900, 3, 1))], axis=2)[:, :, ::-1]
    wide = efect.Sample.from_array(wide, ["c", "b", "a"], TIMES)
    assert efect.compare(report, wide).error == result.error


def test_another_distribution_does_not_reproduce_a_report() -> None:
    report = modeler_report()
    shifted = normal_values(800, seed=7)
    shifted[:, 2, 0] += 30.0
    result = efect.compare(
        report, efect.Sample.from_array(shifted, VARIABLES, TIMES), alpha=0.01
    )
    assert not result.reproduced
    assert result.p_value < result.alpha == 0.01
    assert (result.variable, result.time) == ("a", 2.5)
    assert result.variable_errors[0] > result.variable_errors[1]


def test_a_sample_which_does_not_fit_a_report_is_refused() -> None:
    report = modeler_report()
    values = normal_values(800, seed=7)
    with pytest.raises(ValueError, match="needs 800"):
        efect.compare(report, efect.Sample.from_array(values[:700], VARIABLES, TIMES))
    with pytest.raises(ValueError, match="no variable b"):
        efect.compare(report, efect.Sample.from_array(values, ["a", "c"], TIMES))
    with pytest.raises(ValueError, match=r"no time 2\.5"):
        efect.compare(report, efect.Sample.from_array(values, VARIABLES, [0, 1, 2]))
    with pytest.raises(ValueError, match="significance level"):
        efect.compare(
            report, efect.Sample.from_array(values, VARIABLES, TIMES), alpha=1.0
        )
