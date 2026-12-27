from __future__ import annotations

import math

import numpy as np
import pytest
from conftest import TIMES, VARIABLES, normal_values

import efect

#: The replicates of a simulator of another tool: the replicate of an index has the same
#: values in every call.
RESULTS = normal_values(4000, seed=11)


def source(start: int, stop: int) -> np.ndarray:
    return RESULTS[start:stop]


def test_the_workflow_grows_a_sample_until_it_is_reproducible() -> None:
    calls: list[tuple[int, int]] = []
    seen: list[efect.SizeTest] = []

    def counted(start: int, stop: int) -> np.ndarray:
        calls.append((start, stop))
        return source(start, stop)

    outcome = efect.modeler(
        counted,
        variables=VARIABLES,
        times=TIMES,
        threshold=0.2,
        schedule="doubling",
        progress=seen.append,
    )
    assert outcome.accepted
    tests = outcome.tests
    assert tests == seen
    assert len(tests) >= 2
    assert [test.accepted for test in tests] == [False] * (len(tests) - 1) + [True]
    sizes = [test.size for test in tests]
    assert sizes[0] == 100 and sizes == sorted(set(sizes))
    # every replicate is asked for once, in the order of the sizes
    assert calls == list(zip([0, *sizes[:-1]], sizes, strict=True))

    last = tests[-1]
    assert last.statistic == last.mean + 3.0 * last.stdev < 0.2
    assert last.evaluations == len(outcome.errors)
    assert (outcome.errors.mean, outcome.errors.stdev) == (last.mean, last.stdev)
    assert repr(last).startswith(f"SizeTest(size={last.size}, mean=")
    assert repr(outcome) == (
        f"ModelerOutcome(accepted=True, size={last.size}, tests={len(tests)})"
    )

    # the sample is the one of the source, rounded, and the report the one of its half
    expected = efect.Sample.from_array(RESULTS[: last.size], VARIABLES, TIMES)
    expected.round(6)
    assert outcome.sample == expected
    assert outcome.errors == efect.test_reproducibility(expected)
    report = outcome.report
    assert report.sample_size == last.size // 2
    assert report == efect.EfectReport.from_sample(
        expected.subsample(0, last.size // 2),
        error_metric_mean=last.mean,
        error_metric_stdev=last.stdev,
    )

    if len(tests) >= 3:
        law = outcome.power_law
        assert law is not None
        assert law.b < 0.0
        assert law.at(1000.0) == law.a * 1000.0**law.b
        size = law.size_for(0.2)
        assert size is not None
        assert law.at(size) == pytest.approx(0.2)
        assert repr(law) == f"PowerLaw(a={law.a!r}, b={law.b!r})"
    else:
        assert outcome.power_law is None


def test_the_workflow_ends_at_the_largest_size() -> None:
    outcome = efect.modeler(
        source,
        variables=VARIABLES,
        times=TIMES,
        threshold=0.01,
        max_size=350,
        schedule="doubling",
    )
    assert not outcome.accepted
    assert [test.size for test in outcome.tests] == [100, 200, 350]
    assert outcome.sample.size == 350
    assert outcome.report.sample_size == 175
    assert outcome.power_law is not None


def test_the_workflow_follows_its_options() -> None:
    outcome = efect.modeler(
        source,
        variables=VARIABLES,
        times=TIMES,
        threshold=0.5,
        deviations=1.0,
        schedule="doubling",
        initial_size=51,
        max_size=3000,
        growth=3.0,
        sig_figs=3,
        count=20,
        periods=2.0,
        increment=10,
        tolerance=0.5,
        max_evaluations=20,
        seed=4,
    )
    first = outcome.tests[0]
    assert first.size == 52
    assert first.evaluations == 20
    assert first.statistic == first.mean + first.stdev
    assert outcome.report.ecf_nval == 20
    assert outcome.report.sig_figs == 3
    expected = efect.Sample.from_array(RESULTS[: outcome.sample.size], VARIABLES, TIMES)
    expected.round(3)
    assert outcome.sample == expected
    assert outcome.report.ecf_tval[0, 0] == efect.final_value(
        expected.values()[: outcome.sample.size // 2, 0, 0], 2.0
    )


def test_the_workflow_goes_on_from_a_sample() -> None:
    calls: list[tuple[int, int]] = []

    def counted(start: int, stop: int) -> np.ndarray:
        calls.append((start, stop))
        return source(start, stop)

    first = efect.Sample.from_array(RESULTS[:150], VARIABLES, TIMES)
    outcome = efect.modeler(
        counted,
        variables=VARIABLES,
        times=TIMES,
        sample=first,
        threshold=0.2,
        schedule="doubling",
    )
    assert calls[0][0] == 150
    assert outcome.tests[0].size == 150
    # the sample of the caller is not changed
    np.testing.assert_array_equal(first.values(), RESULTS[:150])
    fresh = efect.modeler(source, variables=VARIABLES, times=TIMES, threshold=0.2)
    assert outcome.accepted and fresh.accepted

    with pytest.raises(ValueError, match="other variables or times"):
        efect.modeler(source, variables=["x", "y"], times=TIMES, sample=first)


def test_a_source_which_does_not_fit_is_refused() -> None:
    options = {"variables": VARIABLES, "times": TIMES}
    with pytest.raises(TypeError, match="Simulator or a callable"):
        efect.modeler(RESULTS, **options)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="needs the variables and the times"):
        efect.modeler(source)
    with pytest.raises(TypeError, match="needs the variables and the times"):
        efect.modeler(source, variables=VARIABLES)
    with pytest.raises(
        ValueError, match=r"1000 replicates were asked .* 999 were given"
    ):
        efect.modeler(lambda start, stop: RESULTS[start : stop - 1], **options)
    with pytest.raises(ValueError, match=r"\(replicates, times, variables\)"):
        efect.modeler(lambda start, stop: RESULTS[start:stop, :2], **options)
    with pytest.raises(TypeError, match=r"\(stop - start, times, variables\)"):
        efect.modeler(lambda start, stop: "values", **options)
    with pytest.raises(ValueError, match="not finite"):
        efect.modeler(lambda start, stop: RESULTS[start:stop] * np.nan, **options)
    with pytest.raises(ValueError, match="first size is 4 at least"):
        efect.modeler(source, initial_size=2, schedule="doubling", **options)
    with pytest.raises(ValueError, match="first size is 4 at least"):
        efect.modeler(source, pilot_size=2, **options)
    with pytest.raises(ValueError, match="margin"):
        efect.modeler(source, margin=0.5, **options)
    with pytest.raises(ValueError, match="schedule other is not known"):
        efect.modeler(source, schedule="other", **options)  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="test other is not known"):
        efect.modeler(source, test="other", **options)  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="threshold"):
        efect.modeler(source, threshold=0.0, **options)


def test_an_error_of_a_callable_is_the_one_of_the_caller() -> None:
    def failing(start: int, stop: int) -> np.ndarray:
        raise KeyError("no results")

    with pytest.raises(KeyError, match="no results"):
        efect.modeler(failing, variables=VARIABLES, times=TIMES)

    def stopping(test: efect.SizeTest) -> None:
        raise StopIteration(test.size)

    with pytest.raises(StopIteration) as stopped:
        efect.modeler(source, variables=VARIABLES, times=TIMES, progress=stopping)
    assert stopped.value.value == 1000


def test_a_pilot_predicts_the_size_and_a_test_confirms_it() -> None:
    calls: list[tuple[int, int]] = []

    def counted(start: int, stop: int) -> np.ndarray:
        calls.append((start, stop))
        return source(start, stop)

    outcome = efect.modeler(counted, variables=VARIABLES, times=TIMES, threshold=0.15)
    assert outcome.accepted
    pilot, last = outcome.tests[0], outcome.tests[-1]
    assert pilot.size == 1000 and not pilot.accepted
    # the size the pilot predicts: its statistic falls as the inverse root of the size
    predicted = math.ceil(1.06 * 1000 * (pilot.statistic / 0.15) ** 2)
    assert outcome.tests[1].size == predicted + predicted % 2
    assert len(outcome.tests) <= 3 and len(calls) == len(outcome.tests)
    law = outcome.power_law
    assert law is not None and law.b == -0.5
    assert law.a == last.statistic * math.sqrt(last.size)
    # the report is the one of any EFECT result
    expected = efect.Sample.from_array(RESULTS[: last.size], VARIABLES, TIMES)
    expected.round(6)
    assert outcome.report == efect.EfectReport.from_sample(
        expected.subsample(0, last.size // 2),
        error_metric_mean=last.mean,
        error_metric_stdev=last.stdev,
    )
    other = efect.modeler(
        source, variables=VARIABLES, times=TIMES, threshold=0.15, pilot_size=500
    )
    assert other.tests[0].size == 500 and other.accepted
