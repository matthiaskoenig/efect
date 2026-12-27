# /// script
# requires-python = ">=3.12"
# dependencies = ["matplotlib==3.11.2", "numpy==2.4.4"]
# ///
"""Draws the figures of the examples of `docs/examples.md`.

    cargo build --release -p efect-cli
    uv run scripts/examples_figures.py [--efect target/release/efect] [example ...]

For every example of `examples/index.json` (or the named ones) two figures are written
to `docs/images/examples/`, and a third one for an example with a report of the test `ks`:

- `<example>-trajectories.svg`: the first 1000 replicates of the example, simulated here
  with `efect simulate` and the setup of the index: per variable the median, the band from
  the 5 % to the 95 % quantile and three single replicates.
- `<example>-error.svg`: the EFECT error of the sample sizes of `tests.json`, its mean and
  its mean plus three standard deviations, with the threshold of the EFECT convergence
  point and the power law of the workflow of a modeler.
- `<example>-edf.svg`: the empirical distribution functions of the report of the test `ks`
  (`ks_report.json`) at the last time, one panel per variable.

`scripts/examples_doc.py` shows them on the page and checks that each one exists.
"""

from __future__ import annotations

import argparse
import csv
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import figure_style as style
from examples_doc import EXAMPLES, FIGURES, THRESHOLD, distributions, power_law

#: The replicates of the figure of the trajectories.
REPLICATES = 1000
#: The single replicates it shows.
SINGLE = 3
#: The most variables which are drawn below each other, in one column.
MANY = 12


def simulate(efect: Path, example: dict, directory: Path) -> tuple[list[float], Any]:
    """The times and the values (replicate, time, variable) of the first replicates."""
    import numpy as np

    sample = directory / f"{example['id']}.csv"
    command = [
        str(efect),
        "simulate",
        str(EXAMPLES / example["model"]),
        "--method",
        example["method"],
        "--seed",
        str(example["seed"]),
        "--end",
        str(example["end"]),
        "--steps",
        str(example["steps"]),
        "--negative-propensity",
        example.get("negative_propensity", "error"),
        *(
            ["--system-size", str(example["system_size"])]
            if "system_size" in example
            else []
        ),
        "--size",
        str(REPLICATES),
        "--sample",
        str(sample),
    ]
    for variable in example["variables"]:
        command += ["--variable", variable]
    subprocess.run(command, check=True, capture_output=True)
    with sample.open(newline="") as file:
        reader = csv.reader(file)
        header = next(reader)
        rows = [[float(cell) for cell in row] for row in reader]
    if header[2:] != example["variables"]:
        raise SystemExit(f"{example['id']}: the sample has the columns {header}")
    count = example["steps"] + 1
    table = np.array(rows).reshape(REPLICATES, count, len(header))
    return list(table[0, :, 1]), table[:, :, 2:]


def trajectories(example: dict, times: list[float], values: Any, plt: Any) -> Any:
    """The replicates of every variable over the time."""
    import numpy as np

    variables = example["variables"]
    # one column of panels, and three for an example of many variables
    columns = 1 if len(variables) <= MANY else 3
    rows = math.ceil(len(variables) / columns)
    figure, axes = plt.subplots(
        rows,
        columns,
        # the columns of many variables take the width of two figures side by side
        figsize=(
            style.WIDTH * (1 if columns == 1 else 2),
            0.75 + (1.0 if columns == 1 else 1.15) * rows,
        ),
        sharex=True,
        squeeze=False,
    )
    panels = list(axes.flat)
    for axis in panels[len(variables) :]:
        axis.set_visible(False)
    colors = [style.RED, style.GREEN, style.YELLOW]
    for index, (axis, variable) in enumerate(zip(panels, variables, strict=False)):
        cell = values[:, :, index]
        low, median, high = np.quantile(cell, [0.05, 0.5, 0.95], axis=0)
        axis.fill_between(
            times,
            low,
            high,
            color=style.BLUE,
            alpha=0.25,
            linewidth=0,
            label="5 to 95 %",
        )
        for replicate in range(SINGLE):
            axis.plot(
                times,
                cell[replicate],
                color=colors[replicate],
                linewidth=0.6,
                label="single replicates" if replicate == 0 else None,
            )
        axis.plot(times, median, color=style.BLUE, label="median")
        if columns == 1:
            axis.set_ylabel(variable)
        else:
            # above the power of ten of the axis
            axis.set_title(variable, fontsize="small", pad=11)
        axis.margins(x=0)
        axis.ticklabel_format(axis="y", scilimits=(-3, 4), useOffset=False)
        # a variable which changes by less than the digits of a tick is drawn as constant
        span, level = float(cell.max() - cell.min()), float(np.abs(cell).max())
        if 0 < span < 1e-4 * level:
            axis.set_ylim(median[0] - 0.05 * level, median[0] + 0.05 * level)
    for column in range(columns):
        # the lowest panel of a column which holds a variable
        last = max(
            row for row in range(rows) if row * columns + column < len(variables)
        )
        axes[last, column].set_xlabel("time")
        axes[last, column].tick_params(labelbottom=True)
    figure.align_ylabels()
    handles, labels = axes[0, 0].get_legend_handles_labels()
    order = [
        labels.index(name) for name in ("median", "5 to 95 %", "single replicates")
    ]
    figure.legend(
        [handles[i] for i in order],
        [labels[i] for i in order],
        loc="outside lower center",
        ncols=3,
        handlelength=1.4,
        columnspacing=1.0,
    )
    return figure


def error(tests: list[dict], plt: Any) -> Any:
    """The EFECT error of the tested sample sizes."""
    sizes = [test["size"] for test in tests]
    figure, axis = plt.subplots(figsize=(style.WIDTH, 3.3))
    a, b = power_law(tests)
    ends = [sizes[0] / 1.25, sizes[-1] * 1.25]
    axis.plot(
        ends,
        [a * n**b for n in ends],
        color=style.MUTED,
        linewidth=0.9,
        label=f"power law, exponent {b:.2f}",
    )
    axis.axhline(
        THRESHOLD,
        color=style.RED,
        linestyle="--",
        linewidth=0.9,
        label=f"threshold {THRESHOLD}",
    )
    axis.plot(
        sizes,
        [test["mean"] for test in tests],
        "o",
        color=style.BLUE,
        markerfacecolor="white",
        markersize=4,
        label="mean",
    )
    axis.plot(
        sizes,
        [test["statistic"] for test in tests],
        "o",
        color=style.BLUE,
        markersize=4,
        label="mean + 3 standard deviations",
    )
    accepted = [test for test in tests if test["accepted"]]
    axis.plot(
        [test["size"] for test in accepted],
        [test["statistic"] for test in accepted],
        "o",
        color=style.GREEN,
        markersize=4,
        label="accepted",
    )
    axis.set_xscale("log")
    axis.set_yscale("log")
    low = min(test["mean"] for test in tests)
    high = max(test["statistic"] for test in tests)
    axis.set_ylim(10 ** math.floor(math.log10(low)), 10 ** math.ceil(math.log10(high)))
    axis.set_xlabel("sample size, logarithmic")
    axis.set_ylabel("EFECT error, logarithmic")
    axis.grid(True, which="major")
    figure.legend(loc="outside lower center", ncols=1, handlelength=1.4)
    return figure


def edf(example: dict, report: dict, plt: Any) -> Any:
    """The distribution functions of a report of the test `ks` at the last time."""
    variables = report["variableNames"]
    last = len(report["simulationTimes"]) - 1
    figure, axes = plt.subplots(
        len(variables),
        1,
        figsize=(style.WIDTH, 0.5 + 1.25 * len(variables)),
        squeeze=False,
    )
    for index, (axis, variable) in enumerate(zip(axes[:, 0], variables, strict=True)):
        function = report["distributions"][last * len(variables) + index]
        values = function["values"]
        size = sum(function["counts"])
        shares, count = [], 0
        for step in function["counts"]:
            count += step
            shares.append(count / size)
        if function["exact"]:
            # the function itself: a step at every value
            axis.step(
                [values[0], *values], [0.0, *shares], where="post", color=style.BLUE
            )
        else:
            # known at its knots; a line between them
            axis.plot(values, shares, color=style.BLUE)
        axis.set_ylim(0, 1)
        axis.set_yticks([0, 0.5, 1])
        axis.set_ylabel(variable)
        axis.grid(True, axis="y")
    axes[0, 0].set_title(
        f"{example['id']} at the time {report['simulationTimes'][last]:g}"
    )
    axes[-1, 0].set_xlabel("value")
    return figure


def main() -> None:
    """Draw the figures of the examples."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--efect", type=Path, default=Path("target/release/efect"))
    parser.add_argument("examples", nargs="*", help="the examples, all by default")
    arguments = parser.parse_args()
    if not arguments.efect.is_file():
        raise SystemExit(
            f"{arguments.efect} is no file: cargo build --release -p efect-cli"
        )
    examples = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    known = [example["id"] for example in examples]
    if unknown := sorted(set(arguments.examples) - set(known)):
        raise SystemExit(f"no examples {', '.join(unknown)}")
    plt = style.setup()
    with tempfile.TemporaryDirectory() as directory:
        for example in examples:
            name = example["id"]
            if arguments.examples and name not in arguments.examples:
                continue
            times, values = simulate(
                arguments.efect.resolve(), example, Path(directory)
            )
            style.save(
                trajectories(example, times, values, plt),
                FIGURES / f"{name}-trajectories.svg",
            )
            tests = json.loads((EXAMPLES / name / "tests.json").read_text())
            style.save(error(tests, plt), FIGURES / f"{name}-error.svg")
            if "ks" in (reports := distributions(name)):
                style.save(
                    edf(example, reports["ks"], plt), FIGURES / f"{name}-edf.svg"
                )
            print(name)


if __name__ == "__main__":
    main()
