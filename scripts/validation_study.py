"""Validates the tests `efect`, `ks` and `joint` and measures what they cost.

    maturin develop --release
    python scripts/validation_study.py [--runs 400] [--power-runs 200] [part ...]

Run with the Python of the development environment, which has the package `efect` built
from this tree, and scipy. The parts, all without a name:

- `agreement`: the statistic of Kolmogorov and Smirnov, its exact and its asymptotic
  p-value and the energy distance against `scipy.stats`,
- `calibration`: how often a curator rejects a report of the same model, for every test:
  a modeler with its default sample size and a curator with replicates of another seed,
- `power`: how often a curator rejects when its model differs: the rate `k1` of the
  example `immigration_death` changed by 0.5, 1, 2, 5 and 10 %, and replicates whose times are
  shuffled against each other, which keeps the distribution of every cell,
- `cost`: the replicates, the time and the size of the report of every test for the
  examples of `examples/index.json`, and of the two schedules of the test `efect`; the
  numbers of the three examples of `docs/performance.md` also go to
  `docs/data/performance.json`,
- `dependence`: one pair of samples of the example `immigration_death` whose times are
  shuffled against each other, with the distribution functions of a figure.

The script writes `docs/data/validation.json`; a run of some parts keeps the others.
`scripts/methods_doc.py` draws the figures and writes the tables of the documentation
from this file.
"""

from __future__ import annotations

import argparse
import json
import math
import time
from collections.abc import Callable
from pathlib import Path
from typing import ClassVar

import numpy as np
from scipy import stats

import efect

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
DATA = ROOT / "docs" / "data" / "validation.json"
PERFORMANCE = ROOT / "docs" / "data" / "performance.json"

TESTS = ["efect", "ks", "joint"]
#: The significance level of every curator.
ALPHA = 0.05
#: The tolerance of the tests of distribution functions: their default.
TOLERANCE = 0.05
#: The relative changes of the rate `k1` of the example `immigration_death`.
CHANGES = [0.005, 0.01, 0.02, 0.05, 0.1]
#: The models of the calibration: counts with many equal values, continuous values with
#: dependent times, four variables, and a model with events and two variables.
CALIBRATION = ["immigration_death", "wiener", "chain", "dosing"]
#: The shifts of the last time of the Wiener process, whose standard deviation is 1.41.
SHIFTS = [0.15, 0.25]
#: The shifts of the last time of the independent values, whose standard deviation is 1.
NOISE_SHIFTS = [0.1, 0.15]
#: The number of permutations of the permutation test of the energy statistic.
PERMUTATIONS = 199
#: The examples whose cost is the fastest of three rounds: the ones of the performance page.
BENCHMARKS = ["immigration_death", "seir", "bistable"]

Source = Callable[[int, int], np.ndarray]


def example(name: str) -> dict:
    """The setup of an example of the index."""
    index = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    return next(e for e in index if e["id"] == name)


def simulator(
    name: str, seed: int, values: dict[str, float] | None = None
) -> efect.Simulator:
    """The simulator of an example of the index with a seed."""
    e = example(name)
    steps = e["steps"]
    return efect.Simulator(
        EXAMPLES / e["model"],
        times=[e["end"] * i / steps for i in range(steps + 1)],
        method=e["method"],
        variables=e["variables"],
        seed=seed,
        values=values,
        negative_propensity=e.get("negative_propensity", "error"),
        system_size=e.get("system_size"),
    )


class Wiener:
    """A Wiener process at 21 times from 0 to 2: continuous values, dependent times."""

    variables: ClassVar[list[str]] = ["W"]
    times: ClassVar[np.ndarray] = np.linspace(0.0, 2.0, 21)
    block: ClassVar[int] = 1000
    #: The values of a replicate are the sums of its steps.
    cumulative: ClassVar[bool] = True

    def __init__(self, seed: int) -> None:
        """The process of a seed."""
        self.seed = seed

    def replicates(self, start: int, stop: int) -> np.ndarray:
        """The replicates `start` up to `stop`: the same values in every call."""
        scale = np.sqrt(np.diff(self.times, prepend=0.0)) if self.cumulative else 1.0
        parts = []
        for block in range(start // self.block, (stop - 1) // self.block + 1):
            rng = np.random.default_rng([self.seed, block])
            steps = rng.normal(size=(self.block, len(self.times))) * scale
            first = max(start, block * self.block) - block * self.block
            last = min(stop, (block + 1) * self.block) - block * self.block
            values = np.cumsum(steps, axis=1) if self.cumulative else steps
            parts.append(values[first:last])
        return np.concatenate(parts)[:, :, None]


class Noise(Wiener):
    """Independent standard normal values at 20 times: cells without any dependence."""

    variables: ClassVar[list[str]] = ["N"]
    times: ClassVar[np.ndarray] = np.linspace(0.1, 2.0, 20)
    cumulative: ClassVar[bool] = False


def model(name: str, seed: int, values: dict[str, float] | None = None):
    """A model of the study with a seed: an example of the index, or a process of numpy."""
    if name == "wiener":
        return Wiener(seed)
    if name == "noise":
        return Noise(seed)
    return simulator(name, seed, values)


def frame(source) -> tuple[list[str], np.ndarray]:
    """The variables and the times of a model."""
    return list(source.variables), np.asarray(source.times)


def run_modeler(source, test: str) -> efect.ModelerOutcome | efect.DistributionOutcome:
    """The workflow of a modeler with the defaults of the test."""
    variables, times = frame(source)
    return efect.modeler(source.replicates, variables=variables, times=times, test=test)


def curator_size(report) -> int:
    """The number of replicates the curator of a report needs."""
    return report.sample_size * (2 if isinstance(report, efect.EfectReport) else 1)


def shuffled(values: np.ndarray, rng: np.random.Generator) -> np.ndarray:
    """The replicates with every time shuffled on its own.

    The distribution of every cell stays what it is, and the variables of one time stay
    together; the times no longer depend on each other.
    """
    out = np.empty_like(values)
    for t in range(values.shape[1]):
        out[:, t, :] = values[rng.permutation(values.shape[0]), t, :]
    return out


def permutation_p_value(
    a: np.ndarray, b: np.ndarray, rng: np.random.Generator
) -> float:
    """The p-value of a permutation test of the mean energy distance of projections.

    `a` and `b` are the projections of two samples of one size, a row per direction. The
    statistic is the mean over the directions of `2 * integral (F - G)^2`, and its null
    distribution the one of random relabelings of the pooled replicates, the same
    relabeling for every direction.
    """
    n = a.shape[1]
    pooled = np.concatenate([a, b], axis=1)
    order = np.argsort(pooled, axis=1, kind="stable")
    gaps = np.diff(np.take_along_axis(pooled, order, axis=1), axis=1)
    labels = np.concatenate([np.ones(n), -np.ones(n)])

    def statistic(labels: np.ndarray) -> float:
        difference = np.cumsum(labels[order], axis=1)[:, :-1] / n
        return 2.0 * float((gaps * difference * difference).sum(axis=1).mean())

    observed = statistic(labels)
    above = sum(
        statistic(rng.permutation(labels)) >= observed for _ in range(PERMUTATIONS)
    )
    return (1 + above) / (1 + PERMUTATIONS)


def interval(count: int, runs: int) -> list[float]:
    """The interval of Clopper and Pearson of a rate, of the confidence 95 %."""
    low = stats.beta.ppf(0.025, count, runs - count + 1) if count > 0 else 0.0
    high = stats.beta.ppf(0.975, count + 1, runs - count) if count < runs else 1.0
    return [float(low), float(high)]


def rate(flags: list[bool]) -> dict:
    """A rate with its count and its interval."""
    count = sum(bool(f) for f in flags)
    return {
        "count": count,
        "runs": len(flags),
        "rate": count / len(flags),
        "interval": interval(count, len(flags)),
    }


def agreement() -> dict:
    """The deviations from `scipy.stats` over random samples."""
    rng = np.random.default_rng(1)
    worst = {
        "statistic": 0.0,
        "p_exact_relative": 0.0,
        "p_asymptotic_relative": 0.0,
        "energy_relative": 0.0,
    }
    cases = {"statistic": 0, "p_exact": 0, "p_asymptotic": 0, "energy": 0}
    smallest = 1.0
    for n in (10, 37, 100, 458, 1000, 3050, 5000):
        for m in (n, n + n // 3 + 1):
            for shift in (0.0, 0.05, 0.2, 0.5):
                for ties in (False, True):
                    a, b = rng.normal(size=n), rng.normal(shift, size=m)
                    if ties:
                        a, b = np.round(3 * a), np.round(3 * b)
                    d = efect.ks_statistic(a, b)
                    method = "exact" if n == m else "asymp"
                    try:
                        expected = stats.ks_2samp(a, b, method=method)
                    except RuntimeWarning:
                        continue
                    worst["statistic"] = max(
                        worst["statistic"], abs(d - expected.statistic)
                    )
                    cases["statistic"] += 1
                    if n == m:
                        p = efect.ks_p_value(d, n)
                        reference, key = expected.pvalue, "p_exact"
                    else:
                        p = efect.ks_p_value(d, n, m)
                        reference = stats.kstwobign.sf(math.sqrt(n * m / (n + m)) * d)
                        key = "p_asymptotic"
                    if reference > 1e-300:
                        worst[f"{key}_relative"] = max(
                            worst[f"{key}_relative"], abs(p - reference) / reference
                        )
                        cases[key] += 1
                        smallest = min(smallest, reference)
                    energy = stats.energy_distance(a, b) ** 2
                    worst["energy_relative"] = max(
                        worst["energy_relative"],
                        abs(efect.energy_distance(a, b) - energy) / energy,
                    )
                    cases["energy"] += 1
    return {
        "scipy": __import__("scipy").__version__,
        "cases": cases,
        "largest_deviation": worst,
        "smallest_p_value": smallest,
    }


def curator(report, values: np.ndarray, variables: list[str], times: np.ndarray):
    """The test of a curator with the replicates `values`."""
    sample = efect.Sample.from_array(values, variables, times)
    return efect.compare(report, sample, alpha=ALPHA)


def calibration(runs: int) -> dict:
    """The rejections of a curator of the same model, per model and test."""
    out = {}
    for name in CALIBRATION:
        out[name] = {}
        for test in TESTS:
            started = time.perf_counter()
            p_values, statistics, sizes, tests = [], [], [], []
            consistent, within = [], []
            for run in range(runs):
                source = model(name, 1000 + 2 * run)
                variables, times = frame(source)
                outcome = run_modeler(source, test)
                report = outcome.report
                own = model(name, 1001 + 2 * run).replicates(0, curator_size(report))
                result = curator(report, own, variables, times)
                p_values.append(result.p_value)
                sizes.append(outcome.sample.size)
                if test == "efect":
                    statistics.append(result.error)
                    tests.append(len(outcome.tests))
                    consistent.append(outcome.accepted)
                else:
                    statistics.append(result.statistic)
                    consistent.append(outcome.accepted)
                    within.append(result.within_tolerance)
            entry = {
                "runs": runs,
                "rejected": rate([p < ALPHA for p in p_values]),
                "p_values": sorted(p_values),
                "statistics": sorted(statistics),
                "sample_size": [min(sizes), float(np.mean(sizes)), max(sizes)],
                "modeler_accepted": rate(consistent),
            }
            if test == "efect":
                # how often the size the pilot predicts is confirmed by its first test
                entry["tests"] = {str(k): tests.count(k) for k in sorted(set(tests))}
            else:
                entry["within_tolerance"] = rate(within)
                # the lower bound of the largest difference is above the tolerance
                entry["exceeds_tolerance"] = rate([s > TOLERANCE for s in statistics])
            entry["seconds"] = round(time.perf_counter() - started, 1)
            out[name][test] = entry
            print(name, test, entry["rejected"], entry["seconds"], flush=True)
    return out


def power(runs: int) -> dict:
    """The rejections of a curator whose model differs, per alternative and test."""
    out = {"changes": CHANGES, "runs": runs, "permutations": PERMUTATIONS}
    rng = np.random.default_rng(7)
    out["shifts"] = SHIFTS
    out["noise_shifts"] = NOISE_SHIFTS
    for name, changes, shifts in (
        ("immigration_death", CHANGES, []),
        ("wiener", [], SHIFTS),
        ("noise", [], NOISE_SHIFTS),
    ):
        alternatives = [
            "same",
            *[f"k1 {100 * c:+g} %" for c in changes],
            *[f"last time {shift:+g}" for shift in shifts],
            "shuffled times",
        ]
        rejected = {
            a: {t: [] for t in [*TESTS, "joint permutation"]} for a in alternatives
        }
        within = {a: {t: [] for t in ("ks", "joint")} for a in alternatives}
        started = time.perf_counter()
        for run in range(runs):
            base = model(name, 5000 + 2 * run)
            variables, times = frame(base)
            outcomes = {test: run_modeler(base, test) for test in TESTS}
            size = max(curator_size(o.report) for o in outcomes.values())
            joint = outcomes["joint"].report
            modeler = outcomes["joint"].sample
            projections = joint.project(
                modeler.subsample(joint.calibration_size, modeler.size)
            )
            for alternative, change in zip(
                alternatives,
                [0.0, *changes, *[str(s) for s in shifts], None],
                strict=True,
            ):
                if change is None:
                    own = shuffled(model(name, 5001 + 2 * run).replicates(0, size), rng)
                elif isinstance(change, str):
                    # one cell differs: the values of the last time are shifted
                    own = model(name, 5001 + 2 * run).replicates(0, size).copy()
                    own[:, -1, :] += float(change)
                else:
                    values = {"k1": 10.0 * (1.0 + change)} if change else None
                    own = model(name, 5001 + 2 * run, values).replicates(0, size)
                for test in TESTS:
                    report = outcomes[test].report
                    result = curator(
                        report, own[: curator_size(report)], variables, times
                    )
                    rejected[alternative][test].append(not result.reproduced)
                    if test != "efect":
                        within[alternative][test].append(result.within_tolerance)
                sample = efect.Sample.from_array(
                    own[: joint.sample_size], variables, times
                )
                sample.round(joint.sig_figs)
                p = permutation_p_value(projections, joint.project(sample), rng)
                rejected[alternative]["joint permutation"].append(p < ALPHA)
            if run % 20 == 19:
                print(name, run + 1, round(time.perf_counter() - started), flush=True)
        out[name] = {
            alternative: {
                "rejected": {
                    t: rate(flags) for t, flags in rejected[alternative].items()
                },
                "within_tolerance": {
                    t: rate(flags) for t, flags in within[alternative].items()
                },
            }
            for alternative in alternatives
        }
        for alternative in alternatives:
            print(
                name,
                alternative,
                {t: r["rate"] for t, r in out[name][alternative]["rejected"].items()},
                flush=True,
            )
    return out


def steps(values: np.ndarray, knots: int = 0) -> dict:
    """The distribution function of values for a figure: its knots and its shares."""
    edf = efect.Edf(values, knots)
    return {
        "values": edf.values.tolist(),
        "shares": (np.cumsum(edf.counts) / edf.size).tolist(),
        "exact": edf.exact,
    }


def dependence() -> dict:
    """A sample with the cells of the model and another dependence between its times.

    The modeler and the curator simulate the example `immigration_death` with the seeds 0
    and 1. The times of the sample of the curator are then shuffled against each other:
    every cell keeps its values, a replicate is no trajectory of the model any more.
    """
    name = "immigration_death"
    base = model(name, 0)
    variables, times = frame(base)
    outcomes = {test: run_modeler(base, test) for test in TESTS}
    size = max(curator_size(o.report) for o in outcomes.values())
    own = model(name, 1).replicates(0, size)
    samples = {"same": own, "shuffled times": shuffled(own, np.random.default_rng(11))}
    out: dict = {"model": name, "seeds": [0, 1], "results": {}}
    for label, values in samples.items():
        out["results"][label] = {}
        for test in TESTS:
            report = outcomes[test].report
            result = curator(report, values[: curator_size(report)], variables, times)
            entry = {"reproduced": result.reproduced, "p_value": result.p_value}
            if test == "efect":
                entry["error"] = result.error
            else:
                entry["statistic"] = result.statistic
                entry["rejected"] = result.rejected
            if test == "joint":
                entry["energy"] = result.energy
                entry["direction"] = result.direction
            out["results"][label][test] = entry
    joint = outcomes["joint"].report
    direction = out["results"]["shuffled times"]["joint"]["direction"]
    modeler = outcomes["joint"].sample
    modeler = modeler.subsample(joint.calibration_size, modeler.size)

    def projected(values: np.ndarray) -> np.ndarray:
        sample = efect.Sample.from_array(values[: joint.sample_size], variables, times)
        sample.round(joint.sig_figs)
        return joint.project(sample)[direction]

    # the correlation of the last time with the one 10 times before it, which the cells
    # do not show
    last, before = len(times) - 1, len(times) - 11
    out["correlation"] = {
        "times": [float(times[before]), float(times[last])],
        **{
            label: float(np.corrcoef(values[:, before, 0], values[:, last, 0])[0, 1])
            for label, values in samples.items()
        },
    }
    out["cell"] = {
        "variable": variables[0],
        "time": float(times[last]),
        "report": steps(modeler.values()[:, last, 0]),
        **{
            label: steps(values[: joint.sample_size, last, 0])
            for label, values in samples.items()
        },
    }
    out["projection"] = {
        "direction": direction,
        "report": steps(joint.project(modeler)[direction], 200),
        **{label: steps(projected(values), 200) for label, values in samples.items()},
    }
    return out


class Timed:
    """A source which measures the time of its simulations."""

    def __init__(self, source: efect.Simulator) -> None:
        """The source of a simulator."""
        self.source = source
        self.seconds = 0.0
        self.replicates = 0

    def __call__(self, start: int, stop: int) -> np.ndarray:
        """The replicates `start` up to `stop`."""
        started = time.perf_counter()
        values = self.source.replicates(start, stop)
        self.seconds += time.perf_counter() - started
        self.replicates = max(self.replicates, stop)
        return values


def cost_of(name: str, test: str, schedule: str | None) -> dict:
    """One run of a modeler and a curator of an example with a test."""
    e = example(name)
    source = Timed(simulator(name, e["seed"]))
    variables, times = frame(source.source)
    options = {"schedule": schedule} if schedule else {}
    started = time.perf_counter()
    outcome = efect.modeler(
        source, variables=variables, times=times, test=test, **options
    )
    seconds = time.perf_counter() - started
    report = outcome.report
    size = curator_size(report)
    other = simulator(name, e["seed"] + 1)
    started = time.perf_counter()
    own = other.replicates(0, size)
    simulated = time.perf_counter() - started
    sample = efect.Sample.from_array(own, variables, times)
    started = time.perf_counter()
    result = efect.compare(report, sample, alpha=ALPHA)
    compared = time.perf_counter() - started
    entry = {
        "accepted": outcome.accepted,
        "replicates": source.replicates,
        "sample_size": report.sample_size,
        "seconds": seconds,
        "simulation_seconds": source.seconds,
        "analysis_seconds": seconds - source.seconds,
        "report_bytes": len(report.to_json().encode()),
        "curator_replicates": size,
        "curator_simulation_seconds": simulated,
        "curator_analysis_seconds": compared,
        "reproduced": result.reproduced,
        "p_value": result.p_value,
    }
    if not result.reproduced:
        # a curator of the same model is rejected with the probability of the level at
        # most: the curators of the 20 seeds which follow
        seeds = range(e["seed"] + 2, e["seed"] + 22)
        again = [
            efect.compare(
                report,
                efect.Sample.from_array(
                    simulator(name, seed).replicates(0, size), variables, times
                ),
                alpha=ALPHA,
            ).reproduced
            for seed in seeds
        ]
        entry["other_seeds"] = {
            "first": seeds[0],
            "last": seeds[-1],
            "rejected": again.count(False),
        }
    if test == "efect":
        entry["tests"] = [t.size for t in outcome.tests]
        entry["statistic"] = outcome.tests[-1].statistic
    else:
        entry["hypotheses"] = len(variables) * len(times)
        entry["resolution"] = report.resolution
        entry["statistic"] = result.statistic
        entry["upper"] = result.upper
        entry["within_tolerance"] = result.within_tolerance
        entry["exceeds_tolerance"] = result.exceeds_tolerance
        if test == "joint":
            entry["calibration_size"] = report.calibration_size
            entry["dimension"] = report.dimension
            # the directions and the cells without variance, which are not projected
            entry["hypotheses"] += report.directions - report.dimension
            entry["energy"] = result.energy
    return entry


def cost() -> dict:
    """The cost of every test for every example: the fastest of the rounds."""
    out = {}
    index = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    configurations = [
        ("efect doubling", "efect", "doubling"),
        ("efect pilot", "efect", "pilot"),
        ("ks", "ks", None),
        ("joint", "joint", None),
    ]
    for e in index:
        name = e["id"]
        rounds = 3 if name in BENCHMARKS else 1
        out[name] = {
            "variables": len(e["variables"]),
            "times": e["steps"] + 1,
            "rounds": rounds,
        }
        for label, test, schedule in configurations:
            entries = [cost_of(name, test, schedule) for _ in range(rounds)]
            best = min(entries, key=lambda entry: entry["seconds"])
            for key in ("curator_simulation_seconds", "curator_analysis_seconds"):
                best[key] = min(entry[key] for entry in entries)
            out[name][label] = best
            print(
                name,
                label,
                best["replicates"],
                round(best["seconds"], 3),
                best["report_bytes"],
                best["reproduced"],
                flush=True,
            )
    return out


def performance(costs: dict) -> None:
    """Write the cost of the tests for the examples of the performance page to its data."""
    data = json.loads(PERFORMANCE.read_text())
    rows = {
        "replicates of the modeler": "replicates",
        "simulation [ms]": "simulation_seconds",
        "analysis [ms]": "analysis_seconds",
        "whole run [ms]": "seconds",
        "report [kB]": "report_bytes",
        "replicates of the curator": "curator_replicates",
        "analysis of the curator [ms]": "curator_analysis_seconds",
    }

    def value(entry: dict, key: str) -> float:
        if key.endswith("seconds"):
            return round(1000.0 * entry[key], 1)
        return round(entry[key] / 1000.0, 1) if key.endswith("bytes") else entry[key]

    runs = {
        label: {
            row: [value(costs[name][label], key) for name in data["examples"]]
            for row, key in rows.items()
        }
        for label in ("efect doubling", "efect pilot", "ks", "joint")
    }
    source = (
        "scripts/validation_study.py cost: the fastest of three runs of a modeler with "
        "the Python package on all threads, and the test of a curator"
    )
    # the file is typed by hand, one row a line: the block is its last one and is written
    # in the same way, the rest of the file stays as it is
    lines = [' "tests": {', f'  "source": {json.dumps(source)},', '  "runs": {']
    for label, table in runs.items():
        lines.append(f"   {json.dumps(label)}: {{")
        lines.extend(
            f"    {json.dumps(row)}: {json.dumps(values)},"
            for row, values in table.items()
        )
        lines[-1] = lines[-1].rstrip(",")
        lines.append("   },")
    lines[-1] = "   }"
    lines += ["  }", " }", "}", ""]
    text = PERFORMANCE.read_text()
    start = text.find(',\n "tests": {')
    head = text[:start] if start >= 0 else text.rstrip().removesuffix("}").rstrip()
    text = head + ",\n" + "\n".join(lines)
    if json.loads(text)["tests"]["runs"] != runs:
        raise SystemExit(
            "docs/data/performance.json: the block of the tests is not its last"
        )
    PERFORMANCE.write_text(text)


def main() -> None:
    """Run the parts and write their data."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("parts", nargs="*")
    parser.add_argument("--runs", type=int, default=400)
    parser.add_argument("--power-runs", type=int, default=200)
    args = parser.parse_args()
    parts = args.parts or ["agreement", "calibration", "power", "cost", "dependence"]
    data = json.loads(DATA.read_text()) if DATA.exists() else {}
    data["about"] = (
        "The validation of the tests efect, ks and joint: the agreement with scipy, the "
        "rejections of a curator of the same model and of a model which differs, at the "
        f"significance level {ALPHA}, and the cost of every test. "
        "scripts/validation_study.py writes this file, scripts/methods_doc.py reads it."
    )
    data["version"] = efect.__version__
    data["alpha"] = ALPHA
    for part in parts:
        if part == "agreement":
            data[part] = agreement()
        elif part == "calibration":
            data[part] = calibration(args.runs)
        elif part == "power":
            data[part] = power(args.power_runs)
        elif part == "cost":
            data[part] = cost()
            performance(data[part])
        elif part == "dependence":
            data[part] = dependence()
        else:
            parser.error(f"no part {part}")
        DATA.write_text(json.dumps(data, indent=1) + "\n")
    print(f"wrote {DATA.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
