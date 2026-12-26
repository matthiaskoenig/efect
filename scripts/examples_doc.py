"""Writes `docs/examples.md` from the examples of the repository.

    python scripts/examples_doc.py            write the page
    python scripts/examples_doc.py --check    fail if the page is stale

The page lists every example of `examples/index.json` with the numbers of its report
(`efect_report.json`) and of the sizes tested on the way to it (`tests.json`), so the
documentation states what the repository holds.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
PAGE = ROOT / "docs" / "examples.md"
APP = "https://matthiaskoenig.github.io/efect/"

INTRO = """\
<!-- Written by scripts/examples_doc.py from examples/: do not edit by hand. -->

# Examples

The repository holds {count} examples in [`examples/`]({tree}): the test cases of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) from
[tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024) (MIT license) as SBML
models which carry their own randomness, and two models of our own (`immigration_death` and
`dosing`, which shows an event in a stochastic simulation). Each
has its model `model.xml`, the EFECT report `efect_report.json` which the command line wrote,
and `tests.json`, the sample sizes tested on the way to it. The web application offers all of
them: the name of an example opens it there.

The randomness of an example is either the firings of its reactions (the method `gillespie`)
or a parameter or initial value which the model draws from a distribution (the SBML package
distrib, with the method `deterministic`).

## Overview

Every example is compared at {times} times. The EFECT sample size is the size of the accepted
sample; its report holds half of it. The EFECT error is the mean and the standard deviation of
the error of two random halves of the accepted sample.

| example | method | variables | EFECT sample size | EFECT error | sizes tested |
|---|---|---:|---:|---|---:|
"""

OUTRO = """\
## Reproduce the reports

```bash
cargo build --release -p efect-cli
examples/reports.sh target/release/efect
```

writes the report of every example with `efect modeler` and tests each as a curator with
another seed. `uv run examples/build.py` writes the models and the index from their Antimony
text.

## Differences to the publication

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative. Firing
  the net rate in reverse (`--negative-propensity reverse`) would run the reaction as the
  publication writes it, but as another process, with less noise ([Net rates](cli.md#net-rates)).
- `lorenz` draws its initial values from distributions. The publication runs it with a
  stochastic simulation, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not 1001, which keeps a report below a megabyte.
- The three BioModels cases of the publication are missing, see below.

## Cases of the publication which are not included

The publication tests three models of BioModels with a stochastic simulation. None of them is
an example here, because none runs as a model of particles. Each was run with `efect simulate`
(seed 0, the variables and the end of the publication, 51 times) on the model as BioModels
serves it, with both settings of the [negative propensity](cli.md#net-rates). The replicate 0
ends with these errors of the engine:

| case | variables, end | `error` (default) | `reverse` |
|---|---|---|---|
| Liu2012, cell cycle, [MODEL2004140002](https://www.ebi.ac.uk/biomodels/MODEL2004140002) | `X`, `V`, `Y`, `Z`, `YT`, `Mx`, `My`, `Mz` to 1800 | at t = 0.2756: `the propensity of the reaction reaction_for_Y is -6.000923076923076` | at t = 1.537: `the reaction reaction_for_Mx_consumption takes the amount of Mx from 0.40000000000000036 to -0.5999999999999996: its kinetic law does not vanish with its reactant` |
| Lo2005, blood coagulation, [MODEL1805160001](https://www.ebi.ac.uk/biomodels/MODEL1805160001) | `TF`, `TF_VII`, `VII`, `TF_VIIa`, `VIIa` to 1200 | at t = 3.449: `the reaction R01_forward takes the amount of VII from 0.00000001 to -0.99999999: its kinetic law does not vanish with its reactant` | the same error |
| Banerjee2008, immunotherapy, [MODEL2001130001](https://www.ebi.ac.uk/biomodels/MODEL2001130001) | `x`, `y`, `z` to 10 | at t = 1.575: `the reaction Removal_of_the_interleukin_production takes the amount of z from 0.005 to -0.995: its kinetic law does not vanish with its reactant` | the same error |

The reason is the same for all three. They are models of rate equations whose amounts are on
the scale of concentrations: `VII` starts at 1e-8, `z` at 0.005, `Mx` at 6.4. A firing of the
method of Gillespie changes an amount by the stoichiometry of its reaction, one whole
particle, so the first firing which consumes such a species takes it below zero. The engine
ends the run there and does not clamp the amount. Firing a negative law in reverse does not
help: it removes the negative propensity of Liu2012, whose run then ends at the first such
firing, and the other two never have a negative propensity.

To run them, a model has to be converted to particle numbers with a system size `omega` (the
particles per unit of concentration, the volume times the constant of Avogadro for molar
units): every amount `x` becomes `omega * x`, and every kinetic law `v(x)` becomes
`omega * v(x / omega)`. The models do not state this size, and it sets the noise, so the
conversion would be a model of ours and not the one of BioModels. We do not bend the models;
they stay out until a conversion is part of the tools. The publication ran them with another
simulator, the Gillespie integrator of libRoadRunner
([`code/sim_lib.py`](https://github.com/tjsego/ssr_project_2024/blob/main/code/sim_lib.py)),
which simulates them as they are written, with amounts which leave the non-negative whole numbers.

The publication also has cases of stochastic differential equations and of agent based
models. They are no SBML models of reactions and are not included either; their results can
be tested from files ([`efect test`](cli.md#test)).
"""


def number(value: float) -> str:
    """A float without a trailing `.0`."""
    return f"{value:g}"


def page() -> str:
    """The text of the page."""
    examples = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    steps = {example["steps"] + 1 for example in examples}
    times = " or ".join(str(n) for n in sorted(steps))
    parts = [
        INTRO.format(
            count=len(examples),
            times=times,
            tree="https://github.com/matthiaskoenig/efect/tree/main/examples",
        )
    ]
    details = []
    for example in examples:
        name = example["id"]
        report = json.loads((EXAMPLES / name / "efect_report.json").read_text())
        tests = json.loads((EXAMPLES / name / "tests.json").read_text())
        last = tests[-1]
        if not last["accepted"] or 2 * report["sampleSize"] != last["size"]:
            raise SystemExit(f"the report of {name} is not the one of its tests")
        error = f"{report['errorMetricMean']:.4f} ± {report['errorMetricStDev']:.4f}"
        parts.append(
            f"| [`{name}`](#{name}) | {example['method']} "
            f"| {len(example['variables'])} | {last['size']} | {error} | {len(tests)} |\n"
        )
        variables = ", ".join(f"`{v}`" for v in example["variables"])
        sizes = ", ".join(str(test["size"]) for test in tests)
        options = " ".join(f"-v {v}" for v in example["variables"])
        method = "" if example["method"] == "gillespie" else " --method deterministic"
        seed = "" if example["seed"] == 0 else f" --seed {example['seed']}"
        # the setting of the run which a curator needs too, named where it is not the default
        negative = example.get("negative_propensity", "error")
        if negative != "error":
            method += f" --negative-propensity {negative}"
        setting = "" if negative == "error" else f", negative propensity `{negative}`"
        details.append(
            f"### {name}\n\n"
            f"**{example['title']}.** {example['description']}\n\n"
            f"- Method `{example['method']}`, variables {variables}, "
            f"{example['steps'] + 1} times from 0 to {number(example['end'])}, "
            f"seed {example['seed']}{setting}.\n"
            f"- Sizes tested: {sizes}. The last one is the EFECT sample size; the report "
            f"holds {report['sampleSize']} replicates.\n"
            f"- EFECT error {report['errorMetricMean']:.6f} ± "
            f"{report['errorMetricStDev']:.6f}, statistic {last['statistic']:.6f}, from "
            f"{last['evaluations']} evaluations.\n"
            f"- Source: {example['source']}.\n"
            f"- [Open it in the web application]({APP}?example={name}).\n\n"
            f"```bash\n"
            f"efect modeler examples/{name}/model.xml{method} "
            f"--end {number(example['end'])} --steps {example['steps']}{seed} {options}\n"
            f"```\n\n"
        )
    parts.append("\n## The examples\n\n")
    parts.extend(details)
    parts.append(OUTRO)
    return "".join(parts)


def main() -> None:
    """Writes the page, or checks it with `--check`."""
    text = page()
    if "--check" in sys.argv[1:]:
        if not PAGE.exists() or PAGE.read_text() != text:
            raise SystemExit(
                "docs/examples.md is stale: python scripts/examples_doc.py"
            )
    else:
        PAGE.write_text(text)


if __name__ == "__main__":
    main()
