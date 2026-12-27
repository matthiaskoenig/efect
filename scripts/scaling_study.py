"""Measures how the EFECT error of the test for reproducibility falls with the sample size.

    maturin develop --release
    python scripts/scaling_study.py [--seeds 10] [example ...]

Run with the Python of the development environment, which has the package `efect` built
from this tree. For every example of `examples/index.json` (or the named ones) the
replicates of several seeds are simulated with the setup of the index, and the test for
reproducibility is run at the sample sizes `SIZES`. The script writes
`docs/data/scaling.json`:

- per example and seed, per size: the mean and the standard deviation of the EFECT error
  and the number of evaluations,
- per example: the exponents of the least squares power laws of the mean and of the
  statistic `mean + 3 stdev` over the sizes (seed of the index), and the constants
  `mean * sqrt(n)` and `statistic * sqrt(n)`.

`scripts/methods_doc.py` draws the figures and writes the tables of the documentation
from this file.
"""

from __future__ import annotations

import argparse
import json
import math
import time
from pathlib import Path

import efect

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
DATA = ROOT / "docs" / "data" / "scaling.json"

#: The sample sizes of the study.
SIZES = [250, 500, 1000, 2000, 4000, 8000, 16000]
#: The number of standard deviations and the threshold of the convergence point.
DEVIATIONS = 3.0
THRESHOLD = 0.075


def simulator(example: dict, seed: int) -> efect.Simulator:
    """The simulator of an example of the index with a seed."""
    steps = example["steps"]
    times = [example["end"] * i / steps for i in range(steps + 1)]
    return efect.Simulator(
        EXAMPLES / example["model"],
        times=times,
        method=example["method"],
        variables=example["variables"],
        seed=seed,
        negative_propensity=example.get("negative_propensity", "error"),
        system_size=example.get("system_size"),
    )


def slope(points: list[tuple[float, float]]) -> tuple[float, float]:
    """The least squares line of the logarithms: the factor and the exponent."""
    xs = [math.log(n) for n, _ in points]
    ys = [math.log(y) for _, y in points]
    mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys, strict=True)) / sum(
        (x - mx) ** 2 for x in xs
    )
    return math.exp(my - b * mx), b


def main() -> None:
    """Run the study and write its data."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("examples", nargs="*")
    parser.add_argument("--seeds", type=int, default=10)
    args = parser.parse_args()
    index = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    if args.examples:
        index = [e for e in index if e["id"] in args.examples]
    data = json.loads(DATA.read_text()) if DATA.exists() and args.examples else {}
    data.update(
        about="How the EFECT error of the test for reproducibility falls with the "
        "sample size, written by scripts/scaling_study.py.",
        sizes=SIZES,
        deviations=DEVIATIONS,
        threshold=THRESHOLD,
    )
    examples = data.setdefault("examples", {})
    for example in index:
        started = time.perf_counter()
        seeds = [example["seed"] + s for s in range(args.seeds)]
        runs = []
        for seed in seeds:
            sample = simulator(example, seed).sample(SIZES[-1])
            sample.round(6)
            tests = []
            for size in SIZES:
                errors = efect.test_reproducibility(sample.subsample(0, size))
                tests.append(
                    {
                        "size": size,
                        "mean": errors.mean,
                        "stdev": errors.stdev,
                        "evaluations": len(errors.errors),
                    }
                )
            runs.append({"seed": seed, "tests": tests})
        first = runs[0]["tests"]
        mean_law = slope([(t["size"], t["mean"]) for t in first])
        statistic_law = slope(
            [(t["size"], t["mean"] + DEVIATIONS * t["stdev"]) for t in first]
        )
        examples[example["id"]] = {
            "variables": len(example["variables"]),
            "times": example["steps"] + 1,
            "method": example["method"],
            "mean_law": {"a": mean_law[0], "b": mean_law[1]},
            "statistic_law": {"a": statistic_law[0], "b": statistic_law[1]},
            "runs": runs,
        }
        print(
            f"{example['id']:20s} mean n^{mean_law[1]:.3f} "
            f"statistic n^{statistic_law[1]:.3f} "
            f"({time.perf_counter() - started:.0f} s)",
            flush=True,
        )
    DATA.write_text(json.dumps(data, indent=1) + "\n")


if __name__ == "__main__":
    main()
