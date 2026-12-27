# /// script
# requires-python = ">=3.12"
# dependencies = ["matplotlib==3.11.2"]
# ///
"""Writes the tables and the figures of `docs/performance.md` from its measurements.

    uv run scripts/performance_doc.py            write the tables and the figures
    python scripts/performance_doc.py --check    fail if a table or a figure is stale

The measurements are the numbers of `docs/data/performance.json`, typed once. A table of
the page is the text between `<!-- table: name -->` and `<!-- /table -->`, which this
script writes. The figures are `docs/images/performance/*.svg`.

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
NAMES = ["whole-run", "stages", "shares", "engine"]

#: The stages of the analysis in the order of a run, with their names in a figure.
ANALYSIS = {
    "append and round the sample": "round the sample",
    "draw the halves": "draw the halves",
    "evaluate the ECF rows": "evaluate the ECF rows",
    "sum the halves, distances": "sum the halves",
    "ECFs of the report": "ECFs of the report",
}
SIMULATE = "simulate the replicates"


def number(value: float) -> str:
    """A time in ms as the page prints it: one decimal below 100."""
    return f"{value:.1f}" if value < 100 else f"{value:.0f}"


def whole(value: float) -> str:
    """A time in ms without decimals."""
    return f"{value:.0f}"


def markdown(header: list[str], rows: list[list[str]]) -> str:
    """A table of markdown whose first column is text and whose others are numbers."""
    lines = ["| " + " | ".join(header) + " |"]
    lines.append("|---|" + "---:|" * (len(header) - 1))
    lines.extend("| " + " | ".join(row) + " |" for row in rows)
    return "\n".join(lines)


def by_example(data: dict, table: dict, fmt: Any = number) -> str:
    """A table of stages over the examples."""
    header = ["stage [ms]"] + [f"`{name}`" for name in data["examples"]]
    return markdown(
        header, [[stage, *map(fmt, values)] for stage, values in table.items()]
    )


def history(data: dict, table: dict) -> str:
    """A table of the stages of one example over the three versions of the analysis."""
    rows = []
    for stage, values in table.items():
        if stage == "analysis":
            rows.append(
                ["**analysis** (all but the first two)"]
                + [f"**{whole(v)}**" for v in values]
            )
            speedup = [f"{values[0] / v:.1f}" for v in values]
            rows.append(["speedup of the analysis", "1", *speedup[1:]])
        else:
            rows.append([stage, *map(number, values)])
    return markdown(["stage [ms]", *data["versions"]], rows)


def triples(data: dict, table: dict, total: str, speedup: bool) -> str:
    """A table of the three versions of the analysis in every cell."""
    rows = [
        [stage, *(" / ".join(map(whole, cell)) for cell in cells)]
        for stage, cells in table.items()
    ]
    if speedup:
        ratios = [
            " / ".join(["1"] + [f"{cell[0] / v:.1f}" for v in cell[1:]])
            for cell in table[total]
        ]
        rows.append(["speedup", *ratios])
    return markdown(["stage [ms]"] + [f"`{name}`" for name in data["examples"]], rows)


def engine_stage(data: dict) -> str:
    """The simulation stage with the engine before and the one of 0.107.0."""
    rows = [
        [
            run["run"],
            number(run["before"]),
            number(run["engine_0_107_0"]),
            run["change"],
        ]
        for run in data["current"]["simulation_engine"]
    ]
    header = [
        "simulate the replicates [ms]",
        "engine before",
        "engine of 0.107.0",
        "change",
    ]
    return markdown(header, rows)


def engine_firings(data: dict) -> str:
    """The firings per second of the engine over the reactions of a model."""
    runs = data["engine"]["runs"]

    def rate(model: str, host: str, threads: int, engine: str) -> float:
        return next(
            r["firings_per_second"]
            for r in runs
            if (r["model"], r["host"], r["threads"], r["engine"])
            == (model, host, threads, engine)
        )

    rows = []
    models = sorted({(r["reactions"], r["model"]) for r in runs})
    for host, threads, label in (
        ("native", 1, "native, one thread"),
        ("native", 32, "native, 32 threads"),
        ("wasm", 1, "WebAssembly, one thread"),
    ):
        for reactions, model in models:
            before = rate(model, host, threads, "before")
            after = rate(model, host, threads, "0.107.0")
            rows.append(
                [
                    f"{label}, {reactions} reactions",
                    f"{before / 1e6:.2f}",
                    f"{after / 1e6:.2f}",
                    f"{after / before:.1f}",
                ]
            )
    header = [
        "million firings per second",
        "engine before",
        "engine of 0.107.0",
        "factor",
    ]
    return markdown(header, rows)


def tests(data: dict, column: int) -> str:
    """The cost of the three tests for one example: a quantity a row, a test a column."""
    runs = data["tests"]["runs"]
    names = {
        "efect doubling": "`efect`, `doubling`",
        "efect pilot": "`efect`, `pilot`",
        "ks": "`ks`",
        "joint": "`joint`",
    }

    def fmt(row: str, value: float) -> str:
        if "[ms]" in row:
            return number(value)
        return f"{value:.0f}"

    rows = [
        [row, *(fmt(row, runs[run][row][column]) for run in names)]
        for row in next(iter(runs.values()))
    ]
    return markdown(["", *names.values()], rows)


def tables(data: dict) -> dict[str, str]:
    """Every table of the page by its name."""
    current, past = data["current"], data["history"]
    result = {
        "current-native-all-threads": by_example(data, current["native_all_threads"]),
        "current-native-one-thread": by_example(data, current["native_one_thread"]),
        "current-node": by_example(data, current["node"]),
        "current-page": by_example(data, current["page"], whole),
        "current-simulation-engine": engine_stage(data),
        "engine-firings": engine_firings(data),
        "history-node": triples(data, past["node"], "total", speedup=True),
        "history-page": triples(data, past["page"], "total", speedup=False),
    }
    for column, example in enumerate(data["examples"]):
        result[f"tests-{example}"] = tests(data, column)
    for threads in ("all_threads", "one_thread"):
        for example, table in past[f"native_{threads}"].items():
            name = f"history-native-{threads.replace('_', '-')}-{example}"
            result[name] = history(data, table)
    return result


TABLE = re.compile(
    r"(<!-- table: ([a-z0-9_-]+) -->\n)(?:.*?\n)??(<!-- /table -->)", re.DOTALL
)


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


def stage_times(table: dict, index: int) -> dict[str, float]:
    """The time of the simulation and of every stage of the analysis of one column."""
    times = {"simulate the replicates": table[SIMULATE][index]}
    times.update({label: table[stage][index] for stage, label in ANALYSIS.items()})
    return times


def figure_stages(data: dict, plt: Any) -> Any:
    """The stages of a native run on all threads, before and after the optimizations."""
    colors = [
        style.MUTED,
        style.SKY,
        style.GREEN,
        style.YELLOW,
        style.RED,
        style.PURPLE,
    ]
    labels = ["baseline", "bit preserving", "bucket sums", "now"]
    figure, axes = plt.subplots(3, 1, figsize=(style.WIDTH, 4.9))
    for column, (axis, example) in enumerate(zip(axes, data["examples"], strict=True)):
        past = data["history"]["native_all_threads"][example]
        bars = [stage_times(past, version) for version in range(3)]
        bars.append(stage_times(data["current"]["native_all_threads"], column))
        left = [0.0] * len(bars)
        for color, stage in zip(colors, bars[0], strict=True):
            widths = [bar[stage] for bar in bars]
            axis.barh(labels, widths, left=left, color=color, height=0.72, label=stage)
            left = [a + b for a, b in zip(left, widths, strict=True)]
        for position, total in enumerate(left):
            axis.text(
                total, position, f" {total:.0f}", va="center", ha="left", fontsize=7
            )
        axis.set_xlim(0, max(left) * 1.14)
        axis.invert_yaxis()
        axis.set_title(example)
        axis.tick_params(axis="y", length=0)
    axes[-1].set_xlabel("sum of the stages of a run on 20 threads [ms]")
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


def figure_whole_run(data: dict, plt: Any) -> Any:
    """The whole run in every environment, first version and now."""
    past, current = data["history"], data["current"]
    figure, axes = plt.subplots(3, 1, figsize=(style.WIDTH, 4.6), sharex=True)
    for column, (axis, example) in enumerate(zip(axes, data["examples"], strict=True)):
        one = past["native_one_thread"].get(example)
        rows = {
            "native,\n20 threads": (
                past["native_all_threads"][example]["fastest whole run"][0],
                current["native_all_threads"]["fastest whole run"][column],
            ),
            "native,\n1 thread": (
                one["fastest whole run"][0] if one else None,
                current["native_one_thread"]["fastest whole run"][column],
            ),
            "page,\n20 workers": (
                past["page"]["total"][column][0],
                current["page"]["fastest whole run"][column],
            ),
            "Node, analysis\nalone, 1 thread": (
                past["node"]["total"][column][0],
                current["node"]["total"][column],
            ),
        }
        for position, (before, now) in enumerate(rows.values()):
            if before is not None:
                axis.barh(
                    position - 0.2,
                    before,
                    height=0.36,
                    color=style.MUTED,
                    label="first version" if position == 0 else None,
                )
                axis.text(
                    before * 1.08,
                    position - 0.2,
                    seconds(before),
                    va="center",
                    fontsize=7,
                )
            axis.barh(
                position + 0.2,
                now,
                height=0.36,
                color=style.BLUE,
                label="now" if position == 0 else None,
            )
            axis.text(now * 1.08, position + 0.2, seconds(now), va="center", fontsize=7)
        axis.set_yticks(range(len(rows)), list(rows))
        axis.tick_params(axis="y", length=0)
        axis.invert_yaxis()
        axis.set_xscale("log")
        axis.set_xlim(50, 200_000)
        axis.set_title(example)
    axes[-1].set_xlabel("time of a modeler run [ms], logarithmic")
    handles, names = axes[0].get_legend_handles_labels()
    figure.legend(handles, names, loc="outside lower center", ncols=2, handlelength=1)
    return figure


def seconds(milliseconds: float) -> str:
    """A time for a label: ms below a second, s above."""
    if milliseconds < 1000:
        return f"{milliseconds:.0f} ms"
    return f"{milliseconds / 1000:.1f} s"


def figure_shares(data: dict, plt: Any) -> Any:
    """The share of the simulation, the analysis and the rest of a run now."""
    current = data["current"]
    parts = {
        "simulation": style.BLUE,
        "analysis": style.YELLOW,
        "compile, load": style.MUTED,
    }
    labels, shares = [], []
    for column, example in enumerate(data["examples"]):
        for environment, table in (
            ("native, 20 threads", current["native_all_threads"]),
            ("native, 1 thread", current["native_one_thread"]),
        ):
            simulation = table[SIMULATE][column]
            rest = table["compile the model"][column]
            analysis = sum(table[stage][column] for stage in ANALYSIS)
            analysis += table["write the report"][column]
            labels.append(f"{example}\n{environment}")
            shares.append((simulation, analysis, rest))
        page = current["page"]
        labels.append(f"{example}\npage, 20 workers")
        shares.append(
            (
                page["simulation"][column],
                page["analysis"][column],
                page["compile"][column] + page["load"][column],
            )
        )
    figure, axis = plt.subplots(figsize=(style.WIDTH, 4.3))
    positions = [row + row // 3 * 0.6 for row in range(len(labels))]
    left = [0.0] * len(labels)
    for part, (name, color) in enumerate(parts.items()):
        widths = [100 * share[part] / sum(share) for share in shares]
        axis.barh(positions, widths, left=left, color=color, height=0.74, label=name)
        for position, start, width in zip(positions, left, widths, strict=True):
            if width >= 12:
                axis.text(
                    start + width / 2,
                    position,
                    f"{width:.0f} %",
                    va="center",
                    ha="center",
                    fontsize=7,
                    color="white" if name == "simulation" else style.INK,
                )
        left = [a + b for a, b in zip(left, widths, strict=True)]
    axis.set_yticks(positions, labels)
    axis.tick_params(axis="y", length=0)
    axis.invert_yaxis()
    axis.set_xlim(0, 100)
    axis.set_xlabel("share of the time of a modeler run [%]")
    figure.legend(
        loc="outside lower center", ncols=3, handlelength=1, columnspacing=1.2
    )
    return figure


def figure_engine(data: dict, plt: Any) -> Any:
    """The firings per second of the engine over the reactions of a model."""
    runs = data["engine"]["runs"]
    figure, axis = plt.subplots(figsize=(style.WIDTH, 3.3))
    hosts = (
        ("native", 32, "native, 32 threads", style.BLUE),
        ("native", 1, "native, 1 thread", style.RED),
        ("wasm", 1, "WebAssembly, 1 thread", style.GREEN),
    )
    for host, threads, label, color in hosts:
        for engine, line, marker in (("before", "--", "o"), ("0.107.0", "-", "o")):
            points = sorted(
                (r["reactions"], r["firings_per_second"])
                for r in runs
                if (r["host"], r["threads"], r["engine"]) == (host, threads, engine)
            )
            axis.plot(
                [p[0] for p in points],
                [p[1] for p in points],
                line,
                color=color,
                marker=marker,
                markersize=3.2,
                markerfacecolor=color if engine == "0.107.0" else "white",
                label=label if engine == "0.107.0" else None,
            )
    axis.plot([], [], "-", color=style.INK, label="engine of 0.107.0")
    axis.plot([], [], "--", color=style.INK, label="engine before")
    axis.set_xscale("log")
    axis.set_yscale("log")
    axis.set_xticks([2, 10, 100, 1000], ["2", "10", "100", "1000"])
    axis.minorticks_off()
    axis.set_xlabel("reactions of the model, logarithmic")
    axis.set_ylabel("firings per second, logarithmic")
    axis.grid(True, which="major")
    figure.legend(loc="outside lower center", ncols=2, handlelength=2.2)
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
    draw = {
        "whole-run": figure_whole_run,
        "stages": figure_stages,
        "shares": figure_shares,
        "engine": figure_engine,
    }
    for name in NAMES:
        style.save(draw[name](data, plt), FIGURES / f"{name}.svg")


if __name__ == "__main__":
    main()
