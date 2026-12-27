# /// script
# requires-python = ">=3.13"
# dependencies = ["matplotlib==3.11.2", "numpy==2.4.4", "sde-core>=0.1.3"]
# ///
"""Draws the figures of the external simulator of `docs/external.md`.

    python examples/sde/run.py
    uv run scripts/external_figures.py

Two figures of the example `examples/sde` are written to `docs/images/external/`:

- `din2020-trajectories.svg`: the first 1000 replicates of the stochastic differential
  equation, simulated here with sde-core: per variable the median, the band from the
  5 % to the 95 % quantile and three single replicates.
- `din2020-error.svg`: the EFECT error over the sample size as `results.json` of the
  example holds it, beside the one the publication prints.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import figure_style as style

ROOT = Path(__file__).resolve().parents[1]
EXAMPLE = ROOT / "examples" / "sde"
FIGURES = ROOT / "docs" / "images" / "external"

#: The replicates of the figure of the trajectories.
REPLICATES = 1000
#: The single replicates it shows.
SINGLE = 3
#: The variables, the step and the number of steps of the example.
VARIABLES = ["S", "I", "Q", "N"]
DT = 0.01
STEPS = 1000


def trajectories(plt: Any) -> Any:
    """The replicates of every variable over the time."""
    from itertools import accumulate

    import numpy as np
    import sde

    # the replicates 0 up to 1000 of the seed 0, as the example simulates them, at every
    # step: the times are the sums of the steps
    times = np.array(list(accumulate([DT] * STEPS, initial=0.0)))
    values = np.asarray(
        sde.simulate_array(
            (EXAMPLE / "din2020.xml").read_text(encoding="utf-8"),
            times=times,
            variables=VARIABLES,
            trajectories=REPLICATES,
            seed=0,
            dt=DT,
        )
    ).transpose(0, 2, 1)
    # every tenth step is drawn
    times, values = times[::10], values[:, ::10]
    figure, axes = plt.subplots(
        len(VARIABLES),
        1,
        figsize=(style.WIDTH, 0.75 + 1.0 * len(VARIABLES)),
        sharex=True,
    )
    colors = [style.RED, style.GREEN, style.YELLOW]
    for index, (axis, variable) in enumerate(zip(axes, VARIABLES, strict=True)):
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
        axis.set_ylabel(variable)
        axis.margins(x=0)
    axes[-1].set_xlabel("time")
    figure.align_ylabels()
    handles, labels = axes[0].get_legend_handles_labels()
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


def error(errors: list[dict], plt: Any) -> Any:
    """The EFECT error of the sample sizes, of efect and of the publication."""
    sizes = [entry["size"] for entry in errors]
    figure, axis = plt.subplots(figsize=(style.WIDTH, 3.3))
    axis.errorbar(
        sizes,
        [entry["publication_mean"] for entry in errors],
        yerr=[3 * entry["publication_stdev"] for entry in errors],
        fmt="s",
        color=style.RED,
        markersize=6,
        markerfacecolor="white",
        linewidth=0.9,
        capsize=3,
        label="publication",
    )
    axis.errorbar(
        sizes,
        [entry["mean"] for entry in errors],
        yerr=[3 * entry["stdev"] for entry in errors],
        fmt="o",
        color=style.BLUE,
        markersize=3,
        linewidth=0.9,
        label="efect",
    )
    axis.set_xscale("log")
    axis.set_yscale("log")
    axis.set_xlabel("sample size of a half, logarithmic")
    axis.set_ylabel("EFECT error, logarithmic")
    axis.grid(True, which="major")
    figure.legend(
        loc="outside lower center",
        ncols=2,
        handlelength=1.4,
        title="mean ± 3 standard deviations",
    )
    return figure


def main() -> None:
    """Writes the two figures."""
    plt = style.setup()
    results = json.loads((EXAMPLE / "results.json").read_text())
    style.save(trajectories(plt), FIGURES / "din2020-trajectories.svg")
    style.save(error(results["errors"], plt), FIGURES / "din2020-error.svg")
    print(f"figures: {FIGURES}")


if __name__ == "__main__":
    main()
