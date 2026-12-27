# /// script
# requires-python = ">=3.12"
# dependencies = ["matplotlib==3.11.2"]
# ///
"""Writes the tables and the figures of the pages on the tests from the data of the studies.

    uv run scripts/methods_doc.py            write the tables and the figures
    python scripts/methods_doc.py --check    fail if a table or a figure is stale

The data are `docs/data/scaling.json` (`scripts/scaling_study.py`: the EFECT error over
the sample size), `docs/data/validation.json` (`scripts/validation_study.py`: agreement,
calibration, power and cost of the tests) and the accepted sizes of the examples
(`examples/*/tests.json`). The pages are `docs/methods.md` and `docs/validation.md`. A table
of a page is the text between `<!-- table: name -->` and `<!-- /table -->`, which this
script writes. The figures are `docs/images/methods/*.svg`.

`--check` needs no matplotlib: it compares the tables with the data and checks that every
figure exists and that the pages show every one of them. It does not draw the figures
again, since the bytes of an SVG depend on the version of matplotlib.
"""

from __future__ import annotations

import json
import math
import re
import sys
from pathlib import Path
from statistics import median
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import figure_style as style

ROOT = Path(__file__).resolve().parent.parent
SCALING = ROOT / "docs" / "data" / "scaling.json"
VALIDATION = ROOT / "docs" / "data" / "validation.json"
EXAMPLES = ROOT / "examples"
PAGES = [ROOT / "docs" / "methods.md", ROOT / "docs" / "validation.md"]
FIGURES = ROOT / "docs" / "images" / "methods"

#: The figures of the page.
NAMES = [
    "scaling",
    "sizes",
    "calibration",
    "power",
    "dependence",
    "replicates",
    "report-size",
]

#: The margin of the schedule `pilot` (`efect_core::PILOT_MARGIN`).
MARGIN = 1.06
#: The names of the tests in a table and a figure.
TESTS = {"efect": "`efect`", "ks": "`ks`", "joint": "`joint`"}
COLORS = {
    "efect": style.BLUE,
    "ks": style.RED,
    "joint": style.GREEN,
    "joint permutation": style.YELLOW,
}
MODELS = {
    "immigration_death": "`immigration_death`",
    "chain": "`chain`",
    "dosing": "`dosing`",
    "wiener": "Wiener process",
    "noise": "independent values",
}


def markdown(header: list[str], rows: list[list[str]], text: int = 1) -> str:
    """A table of markdown whose first `text` columns are text, the others numbers."""
    lines = ["| " + " | ".join(header) + " |"]
    lines.append("|" + "---|" * text + "---:|" * (len(header) - text))
    lines.extend("| " + " | ".join(row) + " |" for row in rows)
    return "\n".join(lines)


def whole(value: float) -> str:
    """A whole number with a thin space between its thousands."""
    return f"{round(value):,}".replace(",", "&#8239;")


def percent(value: float) -> str:
    """A rate in percent."""
    return f"{100 * value:.1f} %"


def even(value: float) -> int:
    """The smallest even whole number which is not below a value."""
    size = math.ceil(value)
    return size + size % 2


def sample_size(hypotheses: int, tolerance: float = 0.05, alpha: float = 0.05) -> int:
    """The sample size of the tests of distribution functions (`efect.sample_size`)."""
    return even(max(458, math.ceil(math.log(2 * hypotheses / alpha) / tolerance**2)))


# The EFECT error over the sample size.


def statistic(test: dict, deviations: float) -> float:
    """The statistic of the convergence point of one test."""
    return test["mean"] + deviations * test["stdev"]


def log_mean(values: list[float]) -> float:
    """The geometric mean."""
    return math.exp(sum(math.log(v) for v in values) / len(values))


def scaling(data: dict) -> dict:
    """The constants of the law of the EFECT error and the sizes they predict."""
    deviations, threshold = data["deviations"], data["threshold"]
    rows = {}
    for name, example in data["examples"].items():
        tests = [test for run in example["runs"] for test in run["tests"]]
        constant = log_mean(
            [statistic(t, deviations) * math.sqrt(t["size"]) for t in tests]
        )
        accepted = json.loads((EXAMPLES / name / "tests.json").read_text())
        rows[name] = {
            "cells": example["variables"] * example["times"],
            "mean": example["mean_law"]["b"],
            "statistic": example["statistic_law"]["b"],
            "mean_constant": log_mean(
                [t["mean"] * math.sqrt(t["size"]) for t in tests]
            ),
            "constant": constant,
            "size": (constant / threshold) ** 2,
            "accepted": accepted[-1]["size"],
            "tests": len(accepted),
            "method": example["method"],
        }
    constant = median(row["constant"] for row in rows.values())
    return {
        "rows": rows,
        "constant": constant,
        "size": (constant / threshold) ** 2,
        # what the pilot schedule would simulate for the constant of all models
        "predicted": even(MARGIN * (constant / threshold) ** 2),
    }


def quantile(values: list[float], level: float) -> float:
    """The quantile of values, linear between the order statistics."""
    ordered = sorted(values)
    at = (len(ordered) - 1) * level
    low = math.floor(at)
    high = min(low + 1, len(ordered) - 1)
    return ordered[low] + (ordered[high] - ordered[low]) * (at - low)


def margin(data: dict, pilot: int, size: int) -> float:
    """The square of the 95 % quantile of `c sqrt(n)` at `size` over the one of the pilot."""
    ratios = []
    for example in data["examples"].values():
        for run in example["runs"]:
            tests = {test["size"]: test for test in run["tests"]}
            ratios.append(
                statistic(tests[size], data["deviations"])
                * math.sqrt(size)
                / (statistic(tests[pilot], data["deviations"]) * math.sqrt(pilot))
            )
    return quantile(ratios, 0.95) ** 2


def table_scaling(data: dict) -> str:
    """The exponents, the constants and the sizes of every example."""
    law = scaling(data)
    header = [
        "example",
        "cells",
        "exponent of the mean",
        "exponent of \\(c\\)",
        "\\(\\mu \\sqrt{n}\\)",
        "\\(c \\sqrt{n}\\)",
        "\\(n^{*}\\)",
        "accepted",
    ]
    rows = [
        [
            f"`{name}`",
            str(row["cells"]),
            f"{row['mean']:.3f}",
            f"{row['statistic']:.3f}",
            f"{row['mean_constant']:.2f}",
            f"{row['constant']:.2f}",
            whole(row["size"]),
            whole(row["accepted"]),
        ]
        for name, row in law["rows"].items()
    ]
    return markdown(header, rows)


def table_scaling_summary(data: dict) -> str:
    """The reading of the table above in numbers."""
    law = scaling(data)
    rows = list(law["rows"].values())
    sizes = [row["size"] for row in rows]
    accepted = [row["accepted"] for row in rows]
    ratios = [row["accepted"] / law["predicted"] for row in rows]
    runs = len(next(iter(data["examples"].values()))["runs"])
    lines = [
        f"- {len(rows)} examples, {runs} seeds each, the sizes "
        f"{', '.join(str(n) for n in data['sizes'])}.",
        f"- Exponent of the mean: {min(r['mean'] for r in rows):.3f} to "
        f"{max(r['mean'] for r in rows):.3f}; of the statistic \\(c\\): "
        f"{min(r['statistic'] for r in rows):.3f} to "
        f"{max(r['statistic'] for r in rows):.3f}.",
        f"- \\(c \\sqrt{{n}}\\): {min(r['constant'] for r in rows):.2f} to "
        f"{max(r['constant'] for r in rows):.2f}, the median {law['constant']:.2f}. "
        f"The size \\(n^{{*}}\\) at which \\(c\\) meets the threshold "
        f"{data['threshold']}: {whole(min(sizes))} to {whole(max(sizes))}.",
        f"- One size for every model, from the median constant and the margin {MARGIN}: "
        f"{whole(law['predicted'])}. The accepted sizes of the examples are "
        f"{whole(min(accepted))} to {whole(max(accepted))}, which is {min(ratios):.2f} "
        f"to {max(ratios):.2f} times this size.",
        f"- {sum(row['tests'] == 2 for row in rows)} of the {len(rows)} examples are "
        "accepted by the first test after the pilot.",
        f"- The square of the 95 % quantile of \\(c \\sqrt{{n}}\\) of a larger sample over "
        f"the one of the pilot of 1000 replicates, over all examples and seeds: "
        f"{margin(data, 1000, 8000):.3f} for the size 8000 and "
        f"{margin(data, 1000, 16000):.3f} for the size 16000.",
    ]
    return "\n".join(lines)


def table_sizes(_: dict) -> str:
    """The sample size of the tests of distribution functions."""
    counts = [1, 51, 65, 102, 255, 1734]
    header = ["tolerance \\(\\varepsilon\\)"] + [f"\\(M = {m}\\)" for m in counts]
    rows = [
        [str(tolerance)] + [whole(sample_size(m, tolerance)) for m in counts]
        for tolerance in (0.1, 0.05, 0.02, 0.01)
    ]
    return markdown(header, rows)


# The validation.


def table_agreement(data: dict) -> str:
    """The largest deviations from scipy."""
    a = data["agreement"]
    cases, worst = a["cases"], a["largest_deviation"]
    rows = [
        [
            "statistic of Kolmogorov and Smirnov",
            "`ks_2samp(a, b).statistic`",
            str(cases["statistic"]),
            f"{worst['statistic']:.1e} (absolute)",
        ],
        [
            "exact p-value, equal sizes",
            '`ks_2samp(a, b, method="exact").pvalue`',
            str(cases["p_exact"]),
            f"{worst['p_exact_relative']:.1e} (relative)",
        ],
        [
            "asymptotic p-value, unequal sizes",
            "`kstwobign.sf(sqrt(n m / (n + m)) * d)`",
            str(cases["p_asymptotic"]),
            f"{worst['p_asymptotic_relative']:.1e} (relative)",
        ],
        [
            "energy distance in one dimension",
            "`energy_distance(a, b) ** 2`",
            str(cases["energy"]),
            f"{worst['energy_relative']:.1e} (relative)",
        ],
    ]
    return markdown(["quantity", "scipy", "cases", "largest deviation"], rows, text=2)


def interval(entry: dict) -> str:
    """The interval of a rate in percent."""
    low, high = entry["interval"]
    return f"{100 * low:.1f} to {100 * high:.1f} %"


def table_calibration(data: dict) -> str:
    """The rejections of a curator of the same model."""
    rows = []
    for model, tests in data["calibration"].items():
        for test, entry in tests.items():
            rejected = entry["rejected"]
            low, mean, high = entry["sample_size"]
            exceeds = entry.get("exceeds_tolerance")
            halves = entry["modeler_accepted"]
            rows.append(
                [
                    MODELS[model],
                    TESTS[test],
                    whole(mean) if low == high else f"{whole(low)} to {whole(high)}",
                    f"{rejected['count']} of {rejected['runs']}",
                    percent(rejected["rate"]),
                    interval(rejected),
                    f"{exceeds['count']} of {exceeds['runs']}" if exceeds else "",
                    ""
                    if test == "efect"
                    else f"{halves['runs'] - halves['count']} of {halves['runs']}",
                ]
            )
    header = [
        "model",
        "test",
        "replicates of the modeler",
        "rejected",
        "rate",
        "95 % interval",
        "above the tolerance",
        "halves differ",
    ]
    return markdown(header, rows, text=2)


def table_pilot(data: dict) -> str:
    """How many tests the schedule `pilot` needed in the calibration runs."""
    rows = []
    for model, tests in data["calibration"].items():
        counts = tests["efect"]["tests"]
        runs = tests["efect"]["runs"]
        rows.append(
            [MODELS[model], str(runs)]
            + [
                f"{counts.get(str(k), 0)} ({percent(counts.get(str(k), 0) / runs)})"
                for k in (1, 2, 3)
            ]
            + [str(sum(v for k, v in counts.items() if int(k) > 3))]
        )
    header = ["model", "searches", "1 test", "2 tests", "3 tests", "more"]
    return markdown(header, rows)


def table_power(data: dict) -> str:
    """The rejections of a curator whose model differs."""
    power = data["power"]
    columns = ["efect", "ks", "joint", "joint permutation"]
    rows = []
    for model in ("immigration_death", "wiener", "noise"):
        for alternative, entry in power[model].items():
            if alternative == "same":
                alternative = "the same model"
            elif alternative.startswith("k1"):
                alternative = "`k1` " + alternative[3:]
            elif alternative.startswith("last time"):
                alternative = "the last time shifted by " + alternative[10:].lstrip("+")
            elif alternative == "shuffled times":
                alternative = "times shuffled"
            rows.append(
                [MODELS[model], alternative]
                + [percent(entry["rejected"][c]["rate"]) for c in columns]
            )
    header = [
        "model",
        "curator simulates",
        "`efect`",
        "`ks`",
        "`joint`",
        "permutation of the energy",
    ]
    return markdown(header, rows, text=2)


def table_dependence(data: dict) -> str:
    """One pair of samples with the same cells and another dependence."""
    d = data["dependence"]
    rows = []
    for label, tests in d["results"].items():
        for test, entry in tests.items():
            difference = entry["error"] if test == "efect" else entry["statistic"]
            p = entry["p_value"]
            rows.append(
                [
                    "the model" if label == "same" else "the model, times shuffled",
                    TESTS[test],
                    f"{difference:.4f}",
                    "< 0.001" if p < 0.001 else f"{p:.3f}",
                    "reproduced" if entry["reproduced"] else "not reproduced",
                ]
            )
    header = [
        "sample of the curator",
        "test",
        "EFECT error or largest \\(D\\)",
        "p-value",
        "",
    ]
    table = markdown(header, rows, text=2)
    # the verdict is text
    return table.replace("---:|\n", "---|\n", 1) if table.count("---:|") else table


def table_cost(data: dict) -> str:
    """The replicates and the size of the report of every test for every example."""
    runs = ["efect doubling", "efect pilot", "ks", "joint"]
    rows = []
    for name, entry in data["cost"].items():
        rows.append(
            [f"`{name}`"]
            + [whole(entry[run]["replicates"]) for run in runs]
            + [whole(entry[run]["report_bytes"] / 1000) for run in runs[1:]]
        )
    header = [
        "example",
        "replicates: `efect`, `doubling`",
        "`efect`, `pilot`",
        "`ks`",
        "`joint`",
        "report in kB: `efect`",
        "`ks`",
        "`joint`",
    ]
    return markdown(header, rows)


def span(values: list[int]) -> str:
    """The range of whole numbers as text: one number, or the smallest to the largest."""
    low, high = min(values), max(values)
    return str(low) if low == high else f"{low} to {high}"


def table_cost_summary(data: dict) -> str:
    """The reading of the table of the cost in numbers."""
    cost = data["cost"]
    doubling = sum(e["efect doubling"]["replicates"] for e in cost.values())
    pilot = sum(e["efect pilot"]["replicates"] for e in cost.values())
    tests_doubling = [len(e["efect doubling"]["tests"]) for e in cost.values()]
    tests_pilot = [len(e["efect pilot"]["tests"]) for e in cost.values()]
    share = {
        run: [
            e[run]["replicates"] / e["efect pilot"]["replicates"] for e in cost.values()
        ]
        for run in ("ks", "joint")
    }
    lines = [
        f"- Schedule `pilot` against `doubling`, all {len(cost)} examples: "
        f"{whole(pilot)} against {whole(doubling)} replicates "
        f"({100 * (pilot / doubling - 1):+.1f} %), and {span(tests_pilot)} tests of a "
        f"sample against {span(tests_doubling)}.",
        f"- The test `ks` simulates {100 * min(share['ks']):.0f} to "
        f"{100 * max(share['ks']):.0f} % of the replicates of the test `efect`, the "
        f"test `joint` with its calibration {100 * min(share['joint']):.0f} to "
        f"{100 * max(share['joint']):.0f} %.",
    ]
    ratios = [
        e["efect pilot"]["seconds"] / e["efect doubling"]["seconds"]
        for e in cost.values()
    ]
    lines.append(
        f"- The run of the modeler with the schedule `pilot` takes "
        f"{100 * min(ratios):.0f} to {100 * max(ratios):.0f} % of the time of the "
        f"schedule `doubling`, and less in {sum(r < 1 for r in ratios)} of the "
        f"{len(ratios)} examples (one run each, three for the examples of the "
        f"performance page)."
    )
    for name, entry in cost.items():
        for run in ("efect pilot", "ks", "joint"):
            if entry[run]["reproduced"]:
                continue
            other = entry[run]["other_seeds"]
            lines.append(
                f"- The report of the test `{run.split()[0]}` of `{name}` is not reproduced "
                f"by the curator of the next seed (p-value {entry[run]['p_value']:.3f}), "
                f"and is rejected by {other['rejected']} of the "
                f"{other['last'] - other['first'] + 1} curators of the seeds which follow."
            )
    return "\n".join(lines)


TABLES = {
    "scaling": (SCALING, table_scaling),
    "scaling-summary": (SCALING, table_scaling_summary),
    "sizes": (SCALING, table_sizes),
    "agreement": (VALIDATION, table_agreement),
    "calibration": (VALIDATION, table_calibration),
    "pilot": (VALIDATION, table_pilot),
    "power": (VALIDATION, table_power),
    "dependence": (VALIDATION, table_dependence),
    "cost": (VALIDATION, table_cost),
    "cost-summary": (VALIDATION, table_cost_summary),
}

TABLE = re.compile(
    r"(<!-- table: ([a-z0-9_-]+) -->\n)(?:.*?\n)??(<!-- /table -->)", re.DOTALL
)


def page(data: dict[Path, dict], text: str, used: set[str]) -> str:
    """A page with its tables written from the data; `used` collects their names."""

    def replace(match: re.Match[str]) -> str:
        name = match.group(2)
        if name not in TABLES:
            raise SystemExit(f"no table {name}")
        used.add(name)
        source, write = TABLES[name]
        return match.group(1) + write(data[source]) + "\n" + match.group(3)

    return TABLE.sub(replace, text)


# The figures.


def figure_scaling(data: dict[Path, dict], plt: Any) -> Any:
    """The statistic of the convergence point over the sample size, every example."""
    study = data[SCALING]
    law = scaling(study)
    figure, axis = plt.subplots(figsize=(style.WIDTH, 3.0))
    sizes = study["sizes"]
    for name, example in study["examples"].items():
        means = [
            log_mean(
                [
                    statistic(run["tests"][i], study["deviations"])
                    for run in example["runs"]
                ]
            )
            for i in range(len(sizes))
        ]
        stochastic = example["method"] == "gillespie"
        axis.plot(
            sizes,
            means,
            color=style.BLUE if stochastic else style.RED,
            linewidth=0.7,
            alpha=0.75,
            marker="o",
            markersize=2,
            label=name,
        )
    ends = [sizes[0] / 1.3, sizes[-1] * 1.3]
    axis.plot(
        ends,
        [law["constant"] / math.sqrt(n) for n in ends],
        color=style.INK,
        linestyle="--",
        linewidth=0.9,
    )
    axis.axhline(study["threshold"], color=style.MUTED, linewidth=0.8, linestyle=":")
    axis.text(
        ends[0], study["threshold"] * 0.93, "threshold 0.075", va="top", fontsize=7
    )
    axis.set_xscale("log")
    axis.set_yscale("log")
    axis.set_xlabel("sample size n")
    axis.set_ylabel("mean + 3 standard deviations of the EFECT error")
    axis.set_title("The EFECT error falls as the square root")
    handles = [
        plt.Line2D([], [], color=style.BLUE, marker="o", markersize=2, linewidth=0.7),
        plt.Line2D([], [], color=style.RED, marker="o", markersize=2, linewidth=0.7),
        plt.Line2D([], [], color=style.INK, linestyle="--", linewidth=0.9),
    ]
    axis.legend(
        handles,
        [
            "examples of Gillespie",
            "deterministic examples",
            f"{law['constant']:.2f} / √n",
        ],
        loc="upper right",
    )
    return figure


def figure_sizes(data: dict[Path, dict], plt: Any) -> Any:
    """The size at which the statistic meets the threshold, and the accepted size."""
    law = scaling(data[SCALING])
    names = list(law["rows"])
    figure, axis = plt.subplots(figsize=(style.WIDTH, 4.2))
    positions = range(len(names))
    axis.axvline(law["predicted"], color=style.MUTED, linewidth=0.8, linestyle="--")
    axis.scatter(
        [law["rows"][n]["size"] for n in names],
        positions,
        s=14,
        facecolors="none",
        edgecolors=style.BLUE,
        linewidths=0.9,
        label="n* of the study",
        zorder=3,
    )
    axis.scatter(
        [law["rows"][n]["accepted"] for n in names],
        positions,
        s=14,
        color=style.RED,
        label="accepted size",
        zorder=3,
    )
    axis.set_yticks(list(positions), names)
    axis.invert_yaxis()
    axis.set_xlim(0, 14000)
    axis.set_xticks(range(0, 14001, 4000))
    axis.grid(axis="x")
    axis.tick_params(axis="y", length=0)
    axis.set_xlabel("replicates")
    axis.set_title("Nearly one size for every model")
    handles, labels = axis.get_legend_handles_labels()
    handles.append(plt.Line2D([], [], color=style.MUTED, linestyle="--", linewidth=0.8))
    labels.append("one size for all")
    figure.legend(
        handles, labels, loc="outside lower center", ncols=3, handlelength=1.4
    )
    return figure


def figure_calibration(data: dict[Path, dict], plt: Any) -> Any:
    """The rate of rejections of a curator of the same model, with its interval."""
    calibration = data[VALIDATION]["calibration"]
    figure, axis = plt.subplots(figsize=(style.WIDTH, 2.6))
    models = list(calibration)
    for offset, test in zip((-0.2, 0.0, 0.2), TESTS, strict=True):
        entries = [calibration[m][test]["rejected"] for m in models]
        rates = [100 * e["rate"] for e in entries]
        axis.errorbar(
            [i + offset for i in range(len(models))],
            rates,
            yerr=[
                [
                    r - 100 * e["interval"][0]
                    for r, e in zip(rates, entries, strict=True)
                ],
                [
                    100 * e["interval"][1] - r
                    for r, e in zip(rates, entries, strict=True)
                ],
            ],
            fmt="o",
            markersize=3.5,
            color=COLORS[test],
            capsize=2,
            linewidth=0.9,
            label=test,
        )
    alpha = 100 * data[VALIDATION]["alpha"]
    axis.axhline(alpha, color=style.MUTED, linewidth=0.8, linestyle="--")
    axis.text(
        len(models) - 0.5, alpha, "level 5 % ", va="bottom", ha="right", fontsize=7
    )
    axis.set_xticks(
        range(len(models)), [MODELS[m].strip("`").replace(" ", "\n") for m in models]
    )
    axis.set_xlim(-0.5, len(models) - 0.5)
    axis.set_ylim(0, 7)
    axis.tick_params(axis="x", length=0)
    axis.set_ylabel("rejected reports [%]")
    axis.set_title("A curator of the same model")
    axis.legend(loc="upper left", ncols=3, handletextpad=0.2, columnspacing=1.0)
    return figure


def figure_power(data: dict[Path, dict], plt: Any) -> Any:
    """The rate of rejections over the change of the rate constant."""
    power = data[VALIDATION]["power"]
    changes = power["changes"]
    entries = [
        power["immigration_death"][f"k1 {100 * c:+g} %"]["rejected"] for c in changes
    ]
    figure, axis = plt.subplots(figsize=(style.WIDTH, 2.6))
    labels = {**{t: t for t in TESTS}, "joint permutation": "joint, permutation"}
    for test, label in labels.items():
        axis.plot(
            [100 * c for c in changes],
            [100 * e[test]["rate"] for e in entries],
            color=COLORS[test],
            marker="o",
            markersize=3,
            linestyle="--" if test == "joint permutation" else "-",
            label=label,
        )
    axis.set_xscale("log")
    axis.set_xticks([100 * c for c in changes], [f"{100 * c:g}" for c in changes])
    axis.minorticks_off()
    axis.set_ylim(-3, 103)
    axis.grid(axis="y")
    axis.set_xlabel("change of the rate constant k1 [%]")
    axis.set_ylabel("rejected reports [%]")
    axis.set_title("A curator of a changed model")
    axis.legend(loc="lower right")
    return figure


def steps(axis: Any, edf: dict, **style_: Any) -> None:
    """Draw a distribution function: steps if it is exact, lines between its knots else."""
    values, shares = edf["values"], edf["shares"]
    if edf["exact"]:
        axis.step([values[0], *values], [0.0, *shares], where="post", **style_)
    else:
        axis.plot(values, shares, **style_)


def figure_dependence(data: dict[Path, dict], plt: Any) -> Any:
    """A cell and a projection of a sample whose times are shuffled."""
    d = data[VALIDATION]["dependence"]
    figure, axes = plt.subplots(2, 1, figsize=(style.WIDTH, 4.4))
    panels = [
        (d["cell"], f"{d['cell']['variable']} at the time {d['cell']['time']:g}"),
        (
            d["projection"],
            f"projection on the direction {d['projection']['direction']}",
        ),
    ]
    for axis, (panel, label) in zip(axes, panels, strict=True):
        steps(axis, panel["report"], color=style.BLUE, label="report")
        steps(
            axis,
            panel["shuffled times"],
            color=style.RED,
            linestyle="--",
            label="sample with shuffled times",
        )
        axis.set_xlabel(label)
        axis.set_ylabel("share of the replicates")
        axis.set_ylim(0, 1)
    axes[0].set_title("The same cells, another dependence")
    axes[0].legend(loc="lower right")
    return figure


def figure_replicates(data: dict[Path, dict], plt: Any) -> Any:
    """The replicates a modeler simulates, per test and example."""
    return figure_cost(
        data,
        plt,
        lambda entry: entry["replicates"],
        "replicates of the modeler",
        "Replicates",
        log=False,
    )


def figure_report_size(data: dict[Path, dict], plt: Any) -> Any:
    """The size of the report, per test and example."""
    return figure_cost(
        data,
        plt,
        lambda entry: entry["report_bytes"] / 1000,
        "report [kB]",
        "Size of the report",
        log=True,
    )


def figure_cost(
    data: dict[Path, dict], plt: Any, value: Any, label: str, title: str, log: bool
) -> Any:
    """A number of every test for every example."""
    cost = data[VALIDATION]["cost"]
    names = list(cost)
    figure, axis = plt.subplots(figsize=(style.WIDTH, 4.2))
    runs = {"efect": "efect pilot", "ks": "ks", "joint": "joint"}
    for test, run in runs.items():
        axis.scatter(
            [value(cost[n][run]) for n in names],
            range(len(names)),
            s=14,
            color=COLORS[test],
            label=test,
            zorder=3,
        )
    axis.set_yticks(range(len(names)), names)
    axis.invert_yaxis()
    if log:
        axis.set_xscale("log")
    else:
        axis.set_xlim(0, 14000)
        axis.set_xticks(range(0, 14001, 4000))
    axis.grid(axis="x")
    axis.tick_params(axis="y", length=0)
    axis.set_xlabel(label)
    axis.set_title(title)
    figure.legend(loc="outside lower center", ncols=3, handletextpad=0.2)
    return figure


def main() -> None:
    """Write the tables and the figures, or check them with `--check`."""
    data = {path: json.loads(path.read_text()) for path in (SCALING, VALIDATION)}
    texts = {path: path.read_text() for path in PAGES}
    used: set[str] = set()
    written = {path: page(data, text, used) for path, text in texts.items()}
    if missing := sorted(set(TABLES) - used):
        raise SystemExit(f"the pages lack the tables {', '.join(missing)}")
    shown = {
        name
        for text in texts.values()
        for name in re.findall(r"\]\(images/methods/([a-z-]+)\.svg\)", text)
    }
    if shown != set(NAMES):
        raise SystemExit(
            f"the pages show the figures {sorted(shown)}, not {sorted(NAMES)}"
        )
    if "--check" in sys.argv[1:]:
        for path in PAGES:
            if written[path] != texts[path]:
                raise SystemExit(
                    f"docs/{path.name} is stale: uv run scripts/methods_doc.py"
                )
        on_disk = {path.stem for path in FIGURES.glob("*.svg")}
        if on_disk != set(NAMES):
            raise SystemExit(
                f"docs/images/methods holds {sorted(on_disk)}, not {sorted(NAMES)}: "
                "uv run scripts/methods_doc.py"
            )
        return
    for path in PAGES:
        path.write_text(written[path])
    plt = style.setup()
    draw = {
        "scaling": figure_scaling,
        "sizes": figure_sizes,
        "calibration": figure_calibration,
        "power": figure_power,
        "dependence": figure_dependence,
        "replicates": figure_replicates,
        "report-size": figure_report_size,
    }
    for name in NAMES:
        style.save(draw[name](data, plt), FIGURES / f"{name}.svg")


if __name__ == "__main__":
    main()
