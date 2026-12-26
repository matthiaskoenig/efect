from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest
from conftest import TIMES, VARIABLES, normal_values

import efect


def test_a_sample_grows_by_replicates() -> None:
    sample = efect.Sample(VARIABLES, TIMES)
    assert sample.size == 0 and len(sample) == 0
    assert sample.variables == VARIABLES
    assert sample.times.dtype == np.float64
    np.testing.assert_array_equal(sample.times, TIMES)
    assert sample.values().shape == (0, 3, 2)

    values = normal_values(7)
    sample.push(values[:3])
    sample.push(values[3:])
    assert sample.size == 7 and len(sample) == 7
    assert sample.values().dtype == np.float64
    np.testing.assert_array_equal(sample.values(), values)
    assert repr(sample) == "Sample(size=7, times=3, variables=['a', 'b'])"


def test_values_of_other_types_and_layouts_are_taken() -> None:
    values = np.arange(24).reshape(4, 3, 2)
    sample = efect.Sample.from_array(values.tolist(), VARIABLES, TIMES)
    np.testing.assert_array_equal(sample.values(), values.astype(float))
    # a view which is not contiguous: the logical order counts
    swapped = np.ascontiguousarray(values.transpose(2, 1, 0)).transpose(2, 1, 0)
    assert not swapped.flags["C_CONTIGUOUS"]
    assert efect.Sample.from_array(swapped, VARIABLES, TIMES) == sample
    assert (
        efect.Sample.from_array(values.astype(np.float32), VARIABLES, TIMES) == sample
    )


def test_values_which_do_not_fit_are_refused(sample: efect.Sample) -> None:
    with pytest.raises(ValueError, match=r"\(replicates, times, variables\)"):
        sample.push(np.zeros((2, 2, 3)))
    with pytest.raises(TypeError):
        sample.push(np.zeros((2, 6)))
    bad = np.zeros((1, 3, 2))
    bad[0, 1, 1] = np.nan
    with pytest.raises(ValueError, match=r"variable b at the time 1 .* is not finite"):
        sample.push(bad)
    with pytest.raises(ValueError, match="repeated"):
        efect.Sample(["a", "a"], TIMES)
    with pytest.raises(ValueError, match="a variable and a time"):
        efect.Sample([], TIMES)
    with pytest.raises(ValueError, match="not finite"):
        efect.Sample(["a"], [0.0, np.inf])
    assert sample.size == 400


def test_a_sample_survives_its_text(sample: efect.Sample, tmp_path: Path) -> None:
    text = sample.to_csv()
    assert isinstance(text, str)
    assert text.startswith("replicate,time,a,b\n0,0,")
    assert efect.Sample.from_csv(text) == sample

    path = tmp_path / "sample.csv"
    assert sample.to_csv(path) is None
    assert path.read_text() == text
    assert efect.Sample.from_csv(path) == sample
    assert efect.Sample.from_csv(str(path)) == sample

    with pytest.raises(ValueError, match="header"):
        efect.Sample.from_csv("time,a\n0,1\n")
    with pytest.raises(OSError, match=r"missing\.csv"):
        efect.Sample.from_csv(tmp_path / "missing.csv")


def test_rounding_keeps_the_significant_figures() -> None:
    sample = efect.Sample.from_array([[[123.456, -0.000123456]]], ["a", "b"], [0.0])
    sample.round(4)
    np.testing.assert_array_equal(sample.values(), [[[123.5, -0.0001235]]])
    sample.round(2)
    np.testing.assert_array_equal(sample.values(), [[[120.0, -0.00012]]])


def test_a_subsample_holds_its_replicates(
    sample: efect.Sample, values: np.ndarray
) -> None:
    part = sample.subsample(10, 30)
    assert part.size == 20
    np.testing.assert_array_equal(part.values(), values[10:30])
    assert sample.subsample(5, 5).size == 0
    with pytest.raises(ValueError, match="of a sample of 400"):
        sample.subsample(0, 401)
    with pytest.raises(ValueError):
        sample.subsample(3, 2)


def test_samples_compare_by_their_values(
    sample: efect.Sample, values: np.ndarray
) -> None:
    assert sample == efect.Sample.from_array(values, VARIABLES, TIMES)
    assert sample != efect.Sample.from_array(values + 1.0, VARIABLES, TIMES)
    assert sample != sample.subsample(0, 399)
    assert sample != "sample"
