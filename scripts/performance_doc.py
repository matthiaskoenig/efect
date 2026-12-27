# /// script
# requires-python = ">=3.12"
# dependencies = ["matplotlib==3.11.2"]
# ///
"""Writes the tables and the figures of `docs/performance.md` from its measurements.

    uv run scripts/performance_doc.py            write the tables and the figures
    python scripts/performance_doc.py --check    fail if a table or a figure is stale

The measurements are `docs/data/performance.json`, which `scripts/performance_study.py`
writes. A table of the page is the text between `<!-- table: name -->` and
`<!-- /table -->`, which this script writes. The figures are
`docs/images/performance/*.svg`.

`--check` needs no matplotlib: it compares the tables with the measurements and checks
that every figure exists and that the page shows every one of them. It does not draw the
figures again, since the bytes of an SVG depend on the version of matplotlib.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import figure_style as style

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "docs" / "data" / "performance.json"
PAGE = ROOT / "docs" / "performance.md"
FIGURES = ROOT / "docs" / "images" / "performance"

#: The figures of the page.
NAMES = ["tests", "libssr"]
TESTS = ["efect", "ks", "joint"]

#: The operations of the comparison with libSSR: the key of the data and the row.
OPERATIONS = {
    "ecf": "ECFs of the cells of the sample",
    "halves": "EFECT error of two halves, one evaluation",
    "test": "test for reproducibility, {evaluations} evaluations",
    "curator": "test of a curator, {evaluations} evaluations",
}

TABLE = re.compile(
    r"(<!-- table: ([a-z0-9_-]+) -->\n)(?:.*?\n)??(<!-- /table -->)", re.DOTALL
)


def number(value: float) -> str:
    """A time in ms as the page prints it: three significant figures below 100."""
    if value < 10:
        return f"{value:.2f}"
    if value < 100:
        return f"{value:.1f}"
    return f"{value:,.0f}".replace(",", "&#8239;")


def time(entry: dict) -> str:
    """The median of a time with its smallest and its largest value."""
    return (
        f"{number(entry['median'])} ({number(entry['min'])} to {number(entry['max'])})"
    )


def count(value: int) -> str:
    """A whole number with thin spaces between its thousands."""
    return f"{value:,}".replace(",", "&#8239;")


def power(value: float) -> str:
    """A small number as a power of ten."""
    if value == 0.0:
        return "0"
    mantissa, exponent = f"{value:.1e}".split("e")
    return f"\\({mantissa} \\cdot 10^{{{int(exponent)}}}\\)"


def markdown(header: list[str], rows: list[list[str]]) -> str:
    """A table of markdown whose first column is text and whose others are numbers."""
    lines = ["| " + " | ".join(header) + " |"]
    lines.append("|---|" + "---:|" * (len(header) - 1))
    lines.extend("| " + " | ".join(row) + " |" for row in rows)
    return "\n".join(lines)


def tests(example: dict) -> str:
    """The modeler and the curator of the three tests for an example."""
    rows = [
        ["replicates of the modeler"]
        + [count(example[test]["replicates"]) for test in TESTS],
    ]
    for stage, name in (
        ("simulation", "simulation [ms]"),
        ("analysis", "analysis [ms]"),
        ("process", "whole run [ms]"),
    ):
        rows.append([name] + [time(example[test]["modeler"][stage]) for test in TESTS])
    rows.append(
        ["report [kB]"]
        + [f"{example[test]['report_bytes'] / 1000:.0f}" for test in TESTS]
    )
    rows.append(
        ["replicates of the curator"]
        + [count(example[test]["curator_replicates"]) for test in TESTS]
    )
    for stage, name in (
        ("simulation", "simulation of the curator [ms]"),
        ("analysis", "analysis of the curator [ms]"),
        ("process", "whole run of the curator [ms]"),
    ):
        rows.append([name] + [time(example[test]["curator"][stage]) for test in TESTS])
    return markdown(["", *(f"`{test}`" for test in TESTS)], rows)


def page_runs(data: dict) -> str:
    """The modeler of the three tests in the page."""
    rows = []
    for name, example in data["page"]["examples"].items():
        for test in TESTS:
            run = example[test]
            rows.append(
                [f"`{name}`, `{test}`", count(run["replicates"])]
                + [
                    time(run[stage])
                    for stage in ("compile", "load", "simulation", "analysis", "total")
                ]
            )
    header = ["run", "replicates", "compile [ms]", "load [ms]", "simulation [ms]"]
    return markdown([*header, "analysis [ms]", "whole run [ms]"], rows)


def libssr(data: dict) -> str:
    """The operations of the test `efect` with efect and with libSSR."""
    block = data["libssr"]
    one, one_numba = (
        block["settings"]["one_thread"],
        block["settings"]["one_thread_numba"],
    )
    every, every_numba = (
        block["settings"]["all_threads"],
        block["settings"]["all_threads_numba"],
    )
    threads = block["machine"]["threads"]
    rows = []
    for key, name in OPERATIONS.items():
        pooled = key in ("test", "curator")
        rows.append(
            [
                name.format(evaluations=block["evaluations"]),
                time(one[f"{key}_efect"]),
                time(one[f"{key}_libssr"]),
                time(one_numba[f"{key}_libssr"]),
                time(every[f"{key}_efect"]),
                time(every[f"{key}_libssr"]) if pooled else "",
                time(every_numba[f"{key}_libssr"]) if pooled else "",
            ]
        )
    return markdown(
        [
            "time [ms]",
            "efect, 1 thread",
            "libSSR, numpy, 1 worker",
            "libSSR, numba, 1 worker",
            f"efect, {threads} threads",
            f"libSSR, numpy, {threads} workers",
            f"libSSR, numba, {threads} workers",
        ],
        rows,
    )


def factors(data: dict) -> str:
    """How many times faster efect is than libSSR, from the medians."""
    block = data["libssr"]
    settings = block["settings"]
    threads = block["machine"]["threads"]

    def factor(own: dict, reference: dict) -> str:
        return f"{reference['median'] / own['median']:.0f}"

    rows = []
    for key, name in OPERATIONS.items():
        pooled = key in ("test", "curator")
        own = settings["one_thread"][f"{key}_efect"]
        rows.append(
            [
                name.format(evaluations=block["evaluations"]),
                factor(own, settings["one_thread"][f"{key}_libssr"]),
                factor(own, settings["one_thread_numba"][f"{key}_libssr"]),
                factor(
                    settings["all_threads"][f"{key}_efect"],
                    settings["all_threads_numba"][f"{key}_libssr"],
                )
                if pooled
                else "",
            ]
        )
    return markdown(
        [
            "libSSR time / efect time",
            "numpy, 1 thread each",
            "numba, 1 thread each",
            f"numba, {threads} threads each",
        ],
        rows,
    )


def first_calls(data: dict) -> str:
    """The first call of libSSR with numba, which compiles, against a later one."""
    settings = data["libssr"]["settings"]
    one, every = settings["one_thread_numba"], settings["all_threads_numba"]
    threads = data["libssr"]["machine"]["threads"]
    rows = [
        [
            "ECFs of the cells of the sample",
            number(one["ecf_libssr_first_call"]["median"]),
            number(one["ecf_libssr"]["median"]),
        ],
        [
            "EFECT error of two halves",
            number(one["halves_libssr_first_call"]["median"]),
            number(one["halves_libssr"]["median"]),
        ],
        [
            f"test for reproducibility, start of the pool of {threads} workers",
            number(every["test_libssr_first_call"]["median"]),
            number(every["test_libssr"]["median"]),
        ],
    ]
    return markdown(["libSSR with numba [ms]", "first call", "later call"], rows)


def agreement(data: dict) -> str:
    """The deviation of the results of efect from the ones of libSSR and scipy."""
    settings = data["libssr"]["settings"]
    worst = {
        key: max(setting[key] for setting in settings.values())
        for key in (
            "ecf_deviation",
            "halves_deviation",
            "test_mean_deviation_in_standard_errors",
        )
    }
    one = settings["one_thread"]
    scipy = one["scipy"]
    rows = [
        [
            "ECF, largest difference of a value",
            "libSSR",
            power(worst["ecf_deviation"]),
        ],
        [
            "EFECT error of two halves, largest difference",
            "libSSR",
            power(worst["halves_deviation"]),
        ],
        [
            "mean EFECT error of the test for reproducibility, difference in standard errors",
            "libSSR",
            f"{worst['test_mean_deviation_in_standard_errors']:.2f}",
        ],
        [
            "statistic of Kolmogorov and Smirnov, largest difference",
            "scipy",
            power(scipy["ks_statistic_deviation"]),
        ],
        [
            "p-value of Kolmogorov and Smirnov, largest difference",
            "scipy",
            power(scipy["ks_p_deviation"]),
        ],
        [
            "energy distance, largest relative difference",
            "scipy",
            power(scipy["energy_relative_deviation"]),
        ],
    ]
    return markdown(["result", "reference", "deviation"], rows)


def scipy(data: dict) -> str:
    """The statistics of the tests `ks` and `joint` with efect and with scipy."""
    block = data["libssr"]["settings"]["one_thread"]["scipy"]
    rows = [
        [
            "statistic and exact p-value of Kolmogorov and Smirnov",
            time(block["ks_efect"]),
            time(block["ks_scipy"]),
        ],
        ["energy distance", time(block["energy_efect"]), time(block["energy_scipy"])],
    ]
    return markdown(["time [ms]", "efect", "scipy"], rows)


def tables(data: dict) -> dict[str, str]:
    """The tables of the page by their name."""
    written = {
        f"tests-{name}": tests(example)
        for name, example in data["tests"]["examples"].items()
    }
    written["page"] = page_runs(data)
    written["libssr"] = libssr(data)
    written["libssr-factors"] = factors(data)
    written["libssr-first-call"] = first_calls(data)
    written["agreement"] = agreement(data)
    written["scipy"] = scipy(data)
    return written


def page(data: dict, text: str) -> str:
    """The page with its tables written from the measurements."""
    written = tables(data)
    used = set()

    def replace(match: re.Match[str]) -> str:
        name = match.group(2)
        if name not in written:
            raise SystemExit(f"docs/performance.md: no table {name}")
        used.add(name)
        return match.group(1) + written[name] + "\n" + match.group(3)

    text = TABLE.sub(replace, text)
    if missing := sorted(set(written) - used):
        raise SystemExit(f"docs/performance.md lacks the tables {', '.join(missing)}")
    return text


def figure_tests(data: dict, plt: Any) -> Any:
    """The simulation and the analysis of a modeler and a curator of the three tests."""
    examples = data["tests"]["examples"]
    figure, axes = plt.subplots(
        1, len(examples), figsize=(2 * style.WIDTH, 2.6), sharey=True
    )
    parts = {"simulation": style.BLUE, "analysis": style.YELLOW}
    for axis, (name, example) in zip(axes, examples.items(), strict=True):
        labels, positions = [], []
        for t, test in enumerate(TESTS):
            for r, role in enumerate(("modeler", "curator")):
                position = t * 2.4 + r
                positions.append(position)
                labels.append(f"{test}\n{role}" if r == 0 else role)
                bottom = 0.0
                for part, color in parts.items():
                    value = example[test][role][part]["median"]
                    axis.bar(
                        position,
                        value,
                        bottom=bottom,
                        color=color,
                        width=0.8,
                        label=part if t == 0 and r == 0 else None,
                    )
                    bottom += value
        axis.set_yscale("log")
        axis.set_ylim(bottom=1.0)
        axis.set_xticks(positions, labels, fontsize=6)
        axis.tick_params(axis="x", length=0)
        axis.set_title(name)
    axes[0].set_ylabel("time [ms]")
    handles, names = axes[0].get_legend_handles_labels()
    figure.legend(
        handles,
        names,
        loc="outside lower center",
        ncols=2,
        handlelength=1,
        columnspacing=1.2,
    )
    return figure


def figure_libssr(data: dict, plt: Any) -> Any:
    """The time of the operations with efect and with libSSR, on a logarithmic axis."""
    block = data["libssr"]
    settings = block["settings"]
    threads = block["machine"]["threads"]
    series = [
        ("efect, 1 thread", "one_thread", "efect", style.BLUE),
        (f"efect, {threads} threads", "all_threads", "efect", style.SKY),
        ("libSSR, numpy, 1 worker", "one_thread", "libssr", style.RED),
        ("libSSR, numba, 1 worker", "one_thread_numba", "libssr", style.YELLOW),
        (
            f"libSSR, numba, {threads} workers",
            "all_threads_numba",
            "libssr",
            style.GREEN,
        ),
    ]
    figure, axis = plt.subplots(figsize=(2 * style.WIDTH, 2.9))
    names = [
        name.format(evaluations=block["evaluations"]).replace(", ", ",\n", 1)
        for name in OPERATIONS.values()
    ]
    height = 0.16
    for index, (label, setting, library, color) in enumerate(series):
        positions, values = [], []
        for row, key in enumerate(OPERATIONS):
            if setting == "all_threads_numba" and key in ("ecf", "halves"):
                # one process whatever the number of workers
                continue
            positions.append(row + (index - 2) * height)
            values.append(settings[setting][f"{key}_{library}"]["median"])
        axis.barh(positions, values, height=height, color=color, label=label)
    axis.set_xscale("log")
    axis.set_yticks(range(len(names)), names)
    axis.tick_params(axis="y", length=0)
    axis.invert_yaxis()
    axis.set_xlabel("time [ms]")
    figure.legend(
        loc="outside lower center", ncols=3, handlelength=1, columnspacing=1.2
    )
    return figure


def main() -> None:
    """Write the tables and the figures, or check them with `--check`."""
    data = json.loads(DATA.read_text())
    text = PAGE.read_text()
    written = page(data, text)
    shown = set(re.findall(r"\]\(images/performance/([a-z-]+)\.svg\)", text))
    if shown != set(NAMES):
        raise SystemExit(
            f"docs/performance.md shows the figures {sorted(shown)}, not {sorted(NAMES)}"
        )
    if "--check" in sys.argv[1:]:
        if written != text:
            raise SystemExit(
                "docs/performance.md is stale: uv run scripts/performance_doc.py"
            )
        on_disk = {path.stem for path in FIGURES.glob("*.svg")}
        if on_disk != set(NAMES):
            raise SystemExit(
                f"docs/images/performance holds {sorted(on_disk)}, not {sorted(NAMES)}: "
                "uv run scripts/performance_doc.py"
            )
        return
    PAGE.write_text(written)
    plt = style.setup()
    draw = {"tests": figure_tests, "libssr": figure_libssr}
    for name in NAMES:
        style.save(draw[name](data, plt), FIGURES / f"{name}.svg")


if __name__ == "__main__":
    main()
