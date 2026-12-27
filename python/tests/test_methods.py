"""The tests `ks` and `joint`: against scipy, and as workflows of a modeler and a curator."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest
from conftest import TIMES, VARIABLES, normal_values

import efect

stats = pytest.importorskip("scipy.stats")


def walk(size: int, seed: int, independent: bool = False) -> np.ndarray:
    """Replicates of a random walk at 3 times and a count: (size, 3, 2).

    With `independent` every time is drawn anew with the distribution it has in the walk,
    so every cell has the same distribution and the times do not depend on each other.
    """
    rng = np.random.default_rng(seed)
    steps = rng.normal(size=(size, 3))
    x = steps * np.sqrt([1.0, 2.0, 3.0]) if independent else np.cumsum(steps, axis=1)
    k = rng.poisson(4.0, size=(size, 3)).astype(float)
    return np.stack([x, k], axis=2)


def as_sample(values: np.ndarray) -> efect.Sample:
    return efect.Sample.from_array(values, VARIABLES, TIMES)


@pytest.mark.parametrize("ties", [False, True])
@pytest.mark.parametrize(("n", "m"), [(40, 40), (300, 300), (250, 310), (1000, 1000)])
def test_the_statistic_and_its_p_value_agree_with_scipy(
    n: int, m: int, ties: bool
) -> None:
    rng = np.random.default_rng(n + m + ties)
    for shift in (0.0, 0.2, 0.5):
        a, b = rng.normal(size=n), rng.normal(shift, size=m)
        if ties:
            a, b = np.round(2 * a), np.round(2 * b)
        statistic = efect.ks_statistic(a, b)
        expected = stats.ks_2samp(a, b, method="exact" if n == m else "asymp")
        assert statistic == pytest.approx(expected.statistic, abs=1e-15)
        if n == m:
            # the exact distribution of two samples of one size
            assert efect.ks_p_value(statistic, n) == pytest.approx(
                expected.pvalue, rel=1e-9, abs=1e-300
            )
        else:
            # the limit distribution of Kolmogorov
            lam = np.sqrt(n * m / (n + m)) * statistic
            assert efect.ks_p_value(statistic, n, m) == pytest.approx(
                stats.kstwobign.sf(lam), rel=1e-9, abs=1e-300
            )
        edf = efect.Edf(a)
        assert edf.exact and edf.size == n
        assert edf.ks(b) == (statistic, statistic)


def test_the_exact_p_value_holds_over_the_whole_range() -> None:
    rng = np.random.default_rng(3)
    checked = 0
    for n in (5, 50, 458, 3050):
        a = np.sort(rng.normal(size=n))
        for k in {1, 2, 3, n // 50 + 1, n // 20 + 1, n // 10 + 1, n // 4, n}:
            # a sample which differs by exactly k / n: scipy counts the same paths
            shifted = np.concatenate([a[k:], a[-1] + 1.0 + np.arange(k)])
            try:
                expected = stats.ks_2samp(a, shifted, method="exact")
            except RuntimeWarning:
                # scipy gives up on its exact count for some statistics
                continue
            assert expected.statistic == pytest.approx(k / n, abs=1e-12)
            assert efect.ks_p_value(k / n, n) == pytest.approx(
                expected.pvalue, rel=1e-8, abs=1e-300
            )
            checked += 1
    assert checked >= 20
    assert efect.ks_p_value(0.0, 10) == 1.0


def test_the_energy_distance_is_the_square_of_the_one_of_scipy() -> None:
    rng = np.random.default_rng(5)
    for n, m, shift, scale in [(200, 200, 0.0, 1.0), (300, 170, 0.4, 2.0)]:
        a, b = rng.normal(size=n), rng.normal(shift, scale, size=m)
        expected = stats.energy_distance(a, b) ** 2
        assert efect.energy_distance(a, b) == pytest.approx(expected, rel=1e-10)
        counts_a, counts_b = rng.poisson(5, size=n), rng.poisson(6, size=m)
        expected = stats.energy_distance(counts_a, counts_b) ** 2
        assert efect.energy_distance(counts_a, counts_b) == pytest.approx(
            expected, rel=1e-10
        )
        assert efect.Edf(a).energy(b) == efect.energy_distance(a, b)


def test_the_procedure_of_holm_follows_its_definition() -> None:
    rng = np.random.default_rng(7)
    p = rng.uniform(size=30) ** 3
    # by its definition: scipy has no procedure of Holm
    order = np.argsort(p)
    adjusted = np.maximum.accumulate(np.minimum(1.0, (30 - np.arange(30)) * p[order]))
    np.testing.assert_allclose(efect.holm(p)[order], adjusted, rtol=1e-15)
    assert efect.holm(p).min() == pytest.approx(min(1.0, 30 * p.min()))


def test_the_sample_size_holds_the_tolerance() -> None:
    n = efect.sample_size(51)
    assert n == 3050 == efect.sample_size(51, 0.05, 0.05)
    assert efect.sample_size(1734) == 4460
    assert efect.sample_size(1, 0.5) == 458
    # the exact probability of a difference above the tolerance, over the cells
    k = int(np.floor(0.05 * n)) + 1
    assert 51 * efect.ks_p_value(k / n, n) <= 0.05
    with pytest.raises(ValueError, match="tolerance"):
        efect.sample_size(10, 0.0)
    with pytest.raises(ValueError, match="significance level"):
        efect.sample_size(10, 0.05, 1.5)


def test_a_compressed_function_bounds_the_statistic() -> None:
    rng = np.random.default_rng(9)
    a, b = rng.normal(size=3000), rng.normal(0.05, size=3000)
    exact = efect.ks_statistic(a, b)
    edf = efect.Edf(a, knots=200)
    assert not edf.exact and len(edf) == 201 and edf.size == 3000
    assert edf.resolution == pytest.approx(14 / 3000)
    lower, upper = edf.ks(b)
    assert lower <= exact <= upper
    assert upper - lower <= 2 * edf.resolution + 2 / 200
    assert edf.at(edf.values[100]) == np.mean(a <= edf.values[100])
    assert edf.energy(b) == pytest.approx(efect.energy_distance(a, b), rel=0.1)
    assert repr(edf) == "Edf(size=3000, knots=201, exact=False)"
    assert efect.Edf(np.round(a)).exact
    with pytest.raises(ValueError, match="no values"):
        efect.Edf([])


def test_a_modeler_and_a_curator_of_the_test_ks(tmp_path: Path) -> None:
    results = normal_values(4000, seed=11)
    outcome = efect.modeler(
        lambda start, stop: results[start:stop],
        variables=VARIABLES,
        times=TIMES,
        test="ks",
    )
    report = outcome.report
    assert isinstance(report, efect.KsReport)
    assert report.test == "ks" and report.version == 1
    assert report.sample_size == efect.sample_size(6) == outcome.sample.size
    assert (report.tolerance, report.alpha, report.knots) == (0.05, 0.05, 200)
    assert report.resolution == pytest.approx(
        report.distribution(0, 0).resolution, abs=1e-3
    )
    assert outcome.accepted and report.halves["p_value"] >= 0.05
    assert report.halves["variable"] in VARIABLES
    assert (
        repr(outcome)
        == f"DistributionOutcome(accepted=True, size={outcome.sample.size})"
    )

    path = tmp_path / "ks.json"
    report.write(path)
    again = efect.read_report(path)
    assert again == report and efect.KsReport.read(path) == report
    assert efect.KsReport.from_json(report.to_json()) == report

    same = efect.compare(report, as_sample(normal_values(3200, seed=12)))
    assert isinstance(same, efect.KsComparison)
    assert same.reproduced and same.rejected == 0 and same.within_tolerance
    assert not same.exceeds_tolerance
    assert same.statistics.shape == (3, 2) == same.adjusted.shape == same.p_values.shape
    assert same.statistic == same.statistics.max() <= same.upper
    other = efect.compare(report, as_sample(normal_values(3200, seed=12, shift=2.0)))
    assert not other.reproduced and other.p_value < 1e-6
    assert other.rejected >= 1 and not other.within_tolerance
    assert other.exceeds_tolerance
    assert (other.adjusted < 0.05).sum() == other.rejected
    with pytest.raises(ValueError, match="the test needs"):
        efect.compare(report, as_sample(normal_values(100)))

    # the report of a sample by itself, and the p-values by their definition
    own = efect.KsReport.from_sample(outcome.sample)
    assert own == report
    # a report claims its tolerance: a sample which is too small for it is refused
    small = outcome.sample.subsample(0, 1000)
    with pytest.raises(ValueError, match="the sample size 1000 is below the"):
        efect.KsReport.from_sample(small)
    assert efect.KsReport.from_sample(small, tolerance=0.1).sample_size == 1000
    curator = as_sample(normal_values(report.sample_size, seed=12))
    curator.round(6)
    exact = efect.KsReport.from_sample(outcome.sample, knots=0)
    result = efect.compare(exact, curator)
    values, mine = curator.values(), outcome.sample.values()
    for t in range(3):
        for v in range(2):
            expected = stats.ks_2samp(mine[:, t, v], values[:, t, v], method="exact")
            assert result.statistics[t, v] == pytest.approx(
                expected.statistic, abs=1e-15
            )
            assert result.p_values[t, v] == pytest.approx(expected.pvalue, rel=1e-8)


def test_a_modeler_and_a_curator_of_the_test_joint(tmp_path: Path) -> None:
    results = walk(6000, seed=1)
    outcome = efect.modeler(
        lambda start, stop: results[start:stop],
        variables=VARIABLES,
        times=TIMES,
        test="joint",
        directions=32,
        calibration=500,
        projection_seed=3,
    )
    report = outcome.report
    assert isinstance(report, efect.JointReport)
    assert (report.directions, report.calibration_size, report.seed) == (32, 500, 3)
    assert report.dimension == 6
    assert report.sample_size == efect.sample_size(32)
    assert outcome.sample.size == 500 + report.sample_size
    assert report.means.shape == (3, 2) == report.stdevs.shape
    # the constants are the ones of the calibration replicates
    np.testing.assert_allclose(report.means, results[:500].mean(axis=0), rtol=1e-5)
    np.testing.assert_allclose(report.stdevs, results[:500].std(axis=0), rtol=1e-5)
    assert outcome.accepted and report.halves["energy"] >= 0.0

    path = tmp_path / "joint.json"
    report.write(path)
    assert efect.read_report(path) == report

    # the projections by their definition
    sample = as_sample(results[500 : 500 + report.sample_size])
    sample.round(6)
    projections = report.project(sample)
    assert projections.shape == (32, report.sample_size)
    standardized = (sample.values() - report.means) / report.stdevs
    direction = report.direction(5)
    assert direction.shape == (6,) and np.linalg.norm(direction) == pytest.approx(1.0)
    np.testing.assert_allclose(
        projections[5], standardized.reshape(-1, 6) @ direction, atol=1e-8
    )
    assert report.projection(5) == efect.Edf(projections[5], knots=200)

    same = efect.compare(report, as_sample(walk(4000, seed=2)))
    assert isinstance(same, efect.JointComparison)
    assert same.reproduced and same.statistics.shape == (32,)
    assert same.energy_low <= same.energy <= same.energy_high
    # the same distribution of every cell, another dependence between the times
    other = as_sample(walk(4000, seed=2, independent=True))
    different = efect.compare(report, other)
    assert not different.reproduced and different.direction is not None
    assert different.energy > 3 * same.energy
    cells = efect.modeler(
        lambda start, stop: results[start:stop],
        variables=VARIABLES,
        times=TIMES,
        test="ks",
    )
    assert efect.compare(cells.report, other).reproduced


def test_two_samples_are_compared_by_either_test() -> None:
    a, b = as_sample(walk(2000, seed=1)), as_sample(walk(2000, seed=2))
    other = as_sample(walk(2000, seed=2, independent=True))
    result = efect.compare_samples(a, b)
    assert result["p_value"] >= 0.05 and result["p_value_method"] == "exact"
    assert result["statistics"].shape == (3, 2)
    assert efect.compare_samples(a, other)["p_value"] >= 0.05
    joint = efect.compare_samples(a, other, test="joint", directions=32)
    assert joint["p_value"] < 1e-6 and joint["dimension"] == 6
    assert joint["statistics"].shape == (32,)
    assert efect.compare_samples(a, b, test="joint")["p_value"] >= 0.05
    # the sliced estimate against the energy distance of the standardized replicates
    x, y = a.values().reshape(2000, 6)[:300], other.values().reshape(2000, 6)[:300]
    small = efect.compare_samples(
        as_sample(x.reshape(300, 3, 2)),
        as_sample(y.reshape(300, 3, 2)),
        test="joint",
        directions=4000,
    )
    pooled = np.concatenate([x, y])
    x, y = ((v - pooled.mean(axis=0)) / pooled.std(axis=0) for v in (x, y))

    def mean_distance(u: np.ndarray, v: np.ndarray) -> float:
        return float(np.linalg.norm(u[:, None, :] - v[None, :, :], axis=2).mean())

    direct = 2 * mean_distance(x, y) - mean_distance(x, x) - mean_distance(y, y)
    assert small["energy"] == pytest.approx(direct, rel=0.03)
    with pytest.raises(ValueError, match="test other is not known"):
        efect.compare_samples(a, b, test="other")  # type: ignore[arg-type]


def test_a_report_of_any_test_is_read(tmp_path: Path, sample: efect.Sample) -> None:
    report = efect.EfectReport.from_sample(
        sample, error_metric_mean=0.1, error_metric_stdev=0.01
    )
    path = tmp_path / "efect.json"
    report.write(path)
    assert efect.read_report(path) == report
    path.write_text('{"test": "other"}')
    with pytest.raises(ValueError, match="is not known"):
        efect.read_report(path)
    with pytest.raises(TypeError, match="EfectReport, a KsReport or a JointReport"):
        efect.compare("report", sample)  # type: ignore[arg-type]
