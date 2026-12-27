"""The examples of the documentation of the package, run as they are printed."""

from __future__ import annotations

import doctest
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


@pytest.mark.parametrize(("page", "examples"), [("python.md", 30), ("external.md", 30)])
def test_the_examples_of_the_documentation(
    page: str, examples: int, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    if page == "external.md":
        # the page simulates with sde-core, which has wheels for Python 3.13 and newer
        pytest.importorskip(
            "sde",
            reason="the examples of docs/external.md need the package sde-core, "
            "which needs Python 3.13 or newer",
        )
    # the examples run from the root of the repository and write beside it: here into
    # a directory of their own, with the models of the repository
    for directory in ("examples", "crates"):
        (tmp_path / directory).symlink_to(ROOT / directory, target_is_directory=True)
    monkeypatch.chdir(tmp_path)
    # a page imports the generator of an example: the next page gets its own
    monkeypatch.syspath_prepend(str(tmp_path))
    results = doctest.testfile(
        str(ROOT / "docs" / page), module_relative=False, encoding="utf-8"
    )
    assert results.attempted > examples
    assert results.failed == 0
