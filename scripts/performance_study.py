"""Measures the numbers of `docs/performance.md` and writes them to `docs/data/performance.json`.

    python scripts/performance_study.py [--runs 7] [--efect target/release/efect] [part ...]

The parts, all of them without a name:

- `tests`: a modeler and a curator of the three tests with the command line, for three
  examples: the replicates, the time of the compilation, the simulation and the analysis as
  the command line reports them (`--json`), the time of the whole process and the size of
  the report.
- `libssr`: the analysis of the test `efect` with the Python package of efect and with
  libSSR, the reference implementation, on the same sample: the ECFs of a sample, the EFECT
  error of two halves, the test for reproducibility with 20 evaluations and the test of a
  curator. With the deviation of the results. And the statistic of Kolmogorov and Smirnov
  and the energy distance against scipy, which libSSR has no counterpart of.
- `page`: a modeler of the three tests in the built page (`--page <url>` of
  `npm run preview`), the times the page measures of its own run.

The Python which runs the script needs efect (the build of this repository), libssr, numba,
numpy and scipy:

    uv venv /path/to/venv --python 3.12
    uv pip install --python /path/to/venv/bin/python ./ libssr numba scipy
    /path/to/venv/bin/python scripts/performance_study.py --efect target/release/efect

libSSR runs with and without numba (`LIBSSR_NO_NUMBA`), efect on one and on all threads
(`RAYON_NUM_THREADS`): every such setting is a process of its own, which this script starts.

Every time is measured `--runs` times, a test for reproducibility and a curator with libSSR
`--reference-runs` times. The file holds the median, the smallest and the
largest one, in milliseconds. `scripts/performance_doc.py` writes the tables and the figures
of the page from the file.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
DATA = ROOT / "docs" / "data" / "performance.json"

#: The examples of the measurements: counts of one variable, counts of five variables with
#: many firings, and continuous values of a model which draws from a distribution.
NAMES = ["immigration_death", "seir", "bistable"]
TESTS = ["efect", "ks", "joint"]
#: The example of the comparison with libSSR.
REFERENCE = "seir"
#: The evaluations of a test for reproducibility in the comparison with libSSR: few, since
#: one evaluation of libSSR on one thread takes seconds. The time grows with their number.
EVALUATIONS = 20
#: The evaluations of the error of two halves which are timed one by one.
HALVES = 10


def example(name: str) -> dict:
    """The setup of an example of the index."""
    index = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    return next(e for e in index if e["id"] == name)


def summary(seconds: list[float]) -> dict[str, float]:
    """The median, the smallest and the largest of times, in milliseconds."""
    ms = [1000.0 * s for s in seconds]
    return {
        "median": round(statistics.median(ms), 3),
        "min": round(min(ms), 3),
        "max": round(max(ms), 3),
    }


def timed(function, runs: int) -> tuple[list[float], object]:
    """The times of `runs` calls of a function, and the result of the last one."""
    seconds, result = [], None
    for _ in range(runs):
        started = time.perf_counter()
        result = function()
        seconds.append(time.perf_counter() - started)
    return seconds, result


# -- the three tests with the command line ---------------------------------------------


def setup(e: dict) -> list[str]:
    """The options of the simulation of an example, of a modeler and a curator."""
    options = ["--method", e["method"]]
    options += ["--negative-propensity", e.get("negative_propensity", "error")]
    if "system_size" in e:
        options += ["--system-size", str(e["system_size"])]
    return options


def command(arguments: list[str]) -> tuple[float, dict]:
    """The time of a run of the command line and what it prints with `--json`."""
    started = time.perf_counter()
    done = subprocess.run(arguments, capture_output=True, text=True, check=False)
    seconds = time.perf_counter() - started
    if done.returncode not in (0, 1):
        raise SystemExit(f"{' '.join(arguments)}:\n{done.stderr}")
    return seconds, json.loads(done.stdout)


def stages(runs: list[tuple[float, dict]]) -> dict:
    """The times of the stages of runs of the command line."""
    through = [run[1]["throughput"] for run in runs]
    return {
        "compile": summary([t["compile_seconds"] for t in through]),
        "simulation": summary([t["simulation_seconds"] for t in through]),
        "analysis": summary([t["analysis_seconds"] for t in through]),
        "process": summary([run[0] for run in runs]),
    }


def tests_part(efect: str, runs: int) -> dict:
    """A modeler and a curator of every test for the examples, with the command line."""
    examples = {}
    with tempfile.TemporaryDirectory() as directory:
        for name in NAMES:
            e = example(name)
            model = str(EXAMPLES / e["model"])
            examples[name] = {}
            for test in TESTS:
                report = str(Path(directory) / f"{name}_{test}.json")
                modeler = [efect, "modeler", model, *setup(e)]
                modeler += ["--end", str(e["end"]), "--steps", str(e["steps"])]
                modeler += ["--seed", str(e["seed"]), "--test", test]
                for variable in e["variables"]:
                    modeler += ["-v", variable]
                modeler += ["-r", report, "--json"]
                made = [command(modeler) for _ in range(runs)]
                # the curator of another seed, with the setup of the modeler
                curator = [efect, "curator", report, model, *setup(e)]
                curator += ["--seed", str(e["seed"] + 1), "--json"]
                checked = [command(curator) for _ in range(runs)]
                last = made[-1][1]
                examples[name][test] = {
                    "replicates": last["throughput"]["replicates"],
                    "report_bytes": Path(report).stat().st_size,
                    "modeler": stages(made),
                    "curator_replicates": checked[-1][1]["throughput"]["replicates"],
                    "curator": stages(checked),
                    "reproduced": checked[-1][1]["reproduced"],
                }
                print(
                    name, test, examples[name][test]["modeler"]["process"], flush=True
                )
    return {
        "runs": runs,
        "threads": os.cpu_count(),
        "examples": examples,
    }


# -- efect and libSSR ------------------------------------------------------------------


def worker(setting: dict) -> dict:
    """The measurements of one process: efect and libSSR with the setting of the process."""
    import libssr
    import numpy as np
    from libssr import compute, consts

    import efect

    runs = setting["runs"]
    # a call of libSSR takes up to minutes: it is timed fewer times
    slow = setting["reference_runs"]
    e = example(REFERENCE)
    steps = e["steps"]
    report = efect.EfectReport.read(EXAMPLES / REFERENCE / "efect_report.json")
    size = 2 * report.sample_size
    source = efect.Simulator(
        EXAMPLES / e["model"],
        times=[e["end"] * i / steps for i in range(steps + 1)],
        method=e["method"],
        variables=e["variables"],
        seed=e["seed"] + 1,
    )
    variables, times = list(source.variables), np.asarray(source.times)
    values = np.ascontiguousarray(source.replicates(0, size))
    n_times, n_variables = values.shape[1], values.shape[2]
    sample = efect.Sample.from_array(values, variables, times)
    by_variable = [np.ascontiguousarray(values[:, :, v]) for v in range(n_variables)]
    results = dict(zip(variables, by_variable, strict=True))
    out: dict = {
        "numba": consts.has_numba,
        "replicates": size,
        "cells": n_times * n_variables,
    }

    # 1. the ECFs of the cells of a sample, one call per cell: the cells with a variance
    cells = [
        np.ascontiguousarray(values[:, t, v])
        for t in range(n_times)
        for v in range(n_variables)
        if values[:, t, v].std() > 0.0
    ]
    out["ecf_cells"] = len(cells)

    def ecfs_efect() -> list:
        return [efect.ecf(cell) for cell in cells]

    def ecfs_libssr() -> list:
        return [
            libssr.ecf(
                cell, libssr.get_eval_info_times(100, float(libssr.eval_final(cell, 5)))
            )
            for cell in cells
        ]

    first, reference = timed(ecfs_libssr, 1)
    out["ecf_libssr_first_call"] = summary(first)
    seconds, reference = timed(ecfs_libssr, slow)
    out["ecf_libssr"] = summary(seconds)
    seconds, own = timed(ecfs_efect, runs)
    out["ecf_efect"] = summary(seconds)
    out["ecf_deviation"] = max(
        float(np.abs(np.asarray(a) - np.asarray(b)).max())
        for a, b in zip(own, reference, strict=True)
    )

    # 2. the EFECT error of two halves of the sample, for the same halves
    rng = np.random.default_rng(2026)
    shuffles = [rng.permutation(size) for _ in range(HALVES)]
    half = size // 2

    def halves_libssr(indices: np.ndarray) -> float:
        return max(
            float(
                compute._test_sampling_impl_shared(part, indices, half, n_times, 100, 5)
            )
            for part in by_variable
        )

    started = time.perf_counter()
    halves_libssr(shuffles[0])
    out["halves_libssr_first_call"] = summary([time.perf_counter() - started])
    seconds, own_seconds, deviation = [], [], 0.0
    for indices in shuffles:
        started = time.perf_counter()
        expected = halves_libssr(indices)
        seconds.append(time.perf_counter() - started)
        started = time.perf_counter()
        error = efect.halves_error(sample, indices[:half])
        own_seconds.append(time.perf_counter() - started)
        deviation = max(deviation, abs(error - expected))
    out["halves_libssr"] = summary(seconds)
    out["halves_efect"] = summary(own_seconds)
    out["halves_deviation"] = deviation

    # 3. the test for reproducibility with a fixed number of evaluations. The halves of
    # libSSR are the ones of the generator of numpy, the halves of efect its own: the
    # distributions agree, the evaluations do not.
    def test_efect() -> efect.ErrorSample:
        return efect.test_reproducibility(
            sample,
            increment=EVALUATIONS // 2,
            tolerance=0.0,
            max_evaluations=EVALUATIONS,
        )

    seconds, errors = timed(test_efect, runs)
    out["test_efect"] = summary(seconds)

    workers = setting["workers"]
    started = time.perf_counter()
    libssr.start_pool(workers)

    def test_libssr() -> list[float]:
        return libssr.sample_efect_error(
            results,
            incr_sampling=EVALUATIONS // 2,
            err_thresh=0.0,
            max_sampling=EVALUATIONS,
            num_workers=workers,
        )[0]

    reference = test_libssr()
    out["test_libssr_first_call"] = summary([time.perf_counter() - started])
    seconds, reference = timed(test_libssr, slow)
    out["test_libssr"] = summary(seconds)
    reference = np.asarray(reference)
    if len(reference) != EVALUATIONS or len(errors.errors) != EVALUATIONS:
        raise SystemExit("the tests for reproducibility have other evaluations")
    standard_error = float(np.hypot(errors.stdev, reference.std())) / np.sqrt(
        EVALUATIONS
    )
    out["test_mean_efect"] = errors.mean
    out["test_mean_libssr"] = float(reference.mean())
    out["test_mean_deviation_in_standard_errors"] = (
        abs(errors.mean - float(reference.mean())) / standard_error
    )

    # 4. the test of a curator: the test for reproducibility of the sample, the error of a
    # half against the report, the p-value. libSSR has no function for it: these are its
    # steps as the publication describes them, with the functions of libSSR.
    def curator_efect() -> efect.Comparison:
        return efect.compare(
            report,
            sample,
            increment=EVALUATIONS // 2,
            tolerance=0.0,
            max_evaluations=EVALUATIONS,
            seed=1,
        )

    read = libssr.EFECTReport.from_json(json.loads(report.to_json()))
    figures = report.sig_figs

    def curator_libssr() -> tuple[float, float]:
        rounded = {
            name: libssr.round_arr_to_sigfigs(part, figures)
            for name, part in results.items()
        }
        evaluations = libssr.sample_efect_error(
            rounded,
            incr_sampling=EVALUATIONS // 2,
            err_thresh=0.0,
            max_sampling=EVALUATIONS,
            num_workers=workers,
        )[0]
        chosen = np.random.default_rng(1).permutation(size)[:half]
        error = 0.0
        for v, name in enumerate(read.variable_names):
            part = rounded[name][chosen]
            for t in range(n_times):
                final = float(read.ecf_tval[t, v])
                grid = libssr.get_eval_info_times(read.ecf_nval, final)
                error = max(
                    error,
                    float(
                        libssr.ecf_compare(
                            libssr.ecf(np.ascontiguousarray(part[:, t]), grid),
                            np.ascontiguousarray(read.ecf_evals[t, v]),
                        )
                    ),
                )
        return error, float(libssr.pval(evaluations, error))

    seconds, (error, probability) = timed(curator_libssr, slow)
    out["curator_libssr"] = summary(seconds)
    seconds, comparison = timed(curator_efect, runs)
    out["curator_efect"] = summary(seconds)
    out["curator_error_efect"] = comparison.error
    out["curator_error_libssr"] = error
    out["curator_p_efect"] = comparison.p_value
    out["curator_p_libssr"] = probability
    libssr.close_pool()

    if setting.get("scipy"):
        out["scipy"] = scipy_part(source, runs)
    return out


def scipy_part(source, runs: int) -> dict:
    """The statistics of the tests `ks` and `joint` of efect and of scipy, per cell."""
    import numpy as np
    from scipy import stats

    import efect

    size = efect.sample_size(len(source.variables) * len(source.times))
    values = np.asarray(source.replicates(0, 2 * size))
    pairs = [
        (
            np.ascontiguousarray(values[:size, t, v]),
            np.ascontiguousarray(values[size:, t, v]),
        )
        for t in range(values.shape[1])
        for v in range(values.shape[2])
        if values[:, t, v].std() > 0.0
    ]

    def ks_efect() -> list[tuple[float, float]]:
        made = []
        for a, b in pairs:
            d = efect.ks_statistic(a, b)
            made.append((d, efect.ks_p_value(d, len(a), len(b))))
        return made

    def ks_scipy() -> list[tuple[float, float]]:
        made = []
        for a, b in pairs:
            result = stats.ks_2samp(a, b, method="exact")
            made.append((float(result.statistic), float(result.pvalue)))
        return made

    def energy_efect() -> list[float]:
        return [efect.energy_distance(a, b) for a, b in pairs]

    def energy_scipy() -> list[float]:
        return [float(stats.energy_distance(a, b)) ** 2 for a, b in pairs]

    out: dict = {"size": size, "cells": len(pairs)}
    seconds, own = timed(ks_efect, runs)
    out["ks_efect"] = summary(seconds)
    seconds, reference = timed(ks_scipy, runs)
    out["ks_scipy"] = summary(seconds)
    own, reference = np.asarray(own), np.asarray(reference)
    out["ks_statistic_deviation"] = float(np.abs(own[:, 0] - reference[:, 0]).max())
    out["ks_p_deviation"] = float(np.abs(own[:, 1] - reference[:, 1]).max())
    seconds, own = timed(energy_efect, runs)
    out["energy_efect"] = summary(seconds)
    seconds, reference = timed(energy_scipy, runs)
    out["energy_scipy"] = summary(seconds)
    own, reference = np.asarray(own), np.asarray(reference)
    out["energy_relative_deviation"] = float(
        (np.abs(own - reference) / reference).max()
    )
    return out


def process(setting: dict) -> dict:
    """The measurements of a setting, in a process of its own."""
    environment = dict(os.environ)
    environment.pop("LIBSSR_NO_NUMBA", None)
    environment.pop("RAYON_NUM_THREADS", None)
    if not setting["numba"]:
        environment["LIBSSR_NO_NUMBA"] = "1"
    if setting["threads"] is not None:
        environment["RAYON_NUM_THREADS"] = str(setting["threads"])
    done = subprocess.run(
        [sys.executable, __file__, "--worker", json.dumps(setting)],
        capture_output=True,
        text=True,
        env=environment,
        check=False,
    )
    if done.returncode != 0:
        raise SystemExit(done.stderr[-4000:])
    return json.loads(done.stdout.splitlines()[-1])


def libssr_part(runs: int, reference_runs: int) -> dict:
    """Efect and libSSR on the same sample, for the settings of both."""
    from importlib.metadata import version

    cpus = os.cpu_count()
    settings = {
        "one_thread": {"threads": 1, "numba": False, "workers": 1, "scipy": True},
        "one_thread_numba": {"threads": 1, "numba": True, "workers": 1},
        "all_threads": {"threads": None, "numba": False, "workers": cpus},
        "all_threads_numba": {"threads": None, "numba": True, "workers": cpus},
    }
    measured = {}
    for name, setting in settings.items():
        measured[name] = process(
            {**setting, "runs": runs, "reference_runs": reference_runs}
        )
        print(
            name,
            measured[name]["test_efect"],
            measured[name]["test_libssr"],
            flush=True,
        )
        if measured[name]["numba"] != setting["numba"]:
            raise SystemExit(f"{name}: numba is not as the setting asks")
    return {
        "example": REFERENCE,
        "runs": runs,
        "reference_runs": reference_runs,
        "evaluations": EVALUATIONS,
        "halves": HALVES,
        "versions": {
            package: version(package)
            for package in ("efect", "libssr", "numba", "numpy", "scipy")
        },
        "settings": measured,
    }


# -- the page --------------------------------------------------------------------------


def page_part(url: str, runs: int) -> dict:
    """A modeler of every test in the built page, as the page measures its run."""
    examples: dict = {}
    stages_of_page = ("compile", "load", "simulation", "analysis", "total")
    for test in TESTS:
        timings = ["node", "scripts/page-timings.mjs", "--test", test]
        timings += ["--repeat", str(runs), "--json", url, *NAMES]
        done = subprocess.run(
            timings,
            capture_output=True,
            text=True,
            cwd=ROOT / "web",
            check=False,
        )
        if done.returncode != 0:
            raise SystemExit(done.stderr[-4000:])
        for run in json.loads(done.stdout):
            entry = {"replicates": run["replicates"]}
            for stage in stages_of_page:
                entry[stage] = summary([ms / 1000.0 for ms in run[stage]])
            examples.setdefault(run["example"], {})[test] = entry
            print(run["example"], test, entry["total"], flush=True)
    return {"runs": runs, "examples": examples}


def machine() -> dict:
    """The machine of a measurement."""
    model = platform.processor()
    info = Path("/proc/cpuinfo")
    if info.is_file():
        for line in info.read_text().splitlines():
            if line.startswith("model name"):
                model = line.split(":", 1)[1].strip()
                break
    return {
        "cpu": model,
        "threads": os.cpu_count(),
        "system": f"{platform.system()} {platform.machine()}",
        "python": platform.python_version(),
        "date": time.strftime("%Y-%m-%d"),
    }


def main() -> None:
    """Runs the parts and writes them to the file of the measurements."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("parts", nargs="*")
    parser.add_argument("--runs", type=int, default=7)
    parser.add_argument(
        "--reference-runs",
        type=int,
        default=3,
        help="the runs of a test for reproducibility and of a curator with libSSR",
    )
    parser.add_argument("--efect", default=str(ROOT / "target" / "release" / "efect"))
    parser.add_argument("--page", help="the URL of the built page, for the part page")
    parser.add_argument("--worker", help=argparse.SUPPRESS)
    arguments = parser.parse_args()
    if arguments.worker:
        print(json.dumps(worker(json.loads(arguments.worker))))
        return
    parts = arguments.parts or ["tests", "libssr", "page"]
    if unknown := set(parts) - {"tests", "libssr", "page"}:
        raise SystemExit(f"no part {', '.join(sorted(unknown))}")
    data = json.loads(DATA.read_text()) if DATA.is_file() else {}
    # the parts of this script only: the file holds nothing else
    data = {key: data[key] for key in ("tests", "page", "libssr") if key in data}
    about = (
        "The measurements of docs/performance.md, written by "
        "scripts/performance_study.py: the median, the smallest and the largest time of "
        "its runs in milliseconds. scripts/performance_doc.py writes the tables and the "
        "figures of the page from this file."
    )
    data = {"about": about, **data}
    for part in parts:
        if part == "tests":
            data["tests"] = {
                "machine": machine(),
                **tests_part(arguments.efect, arguments.runs),
            }
        elif part == "libssr":
            data["libssr"] = {
                "machine": machine(),
                **libssr_part(arguments.runs, arguments.reference_runs),
            }
        elif arguments.page:
            data["page"] = {
                "machine": machine(),
                **page_part(arguments.page, arguments.runs),
            }
        else:
            print("the part page needs --page <url>, skipped")
            continue
        DATA.write_text(json.dumps(data, indent=1) + "\n")


if __name__ == "__main__":
    main()
