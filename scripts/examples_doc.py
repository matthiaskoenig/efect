"""Writes `docs/examples.md` from the examples of the repository.

    python scripts/examples_doc.py            write the page
    python scripts/examples_doc.py --check    fail if the page is stale

The page lists every example of `examples/index.json` with the numbers of its report
(`efect_report.json`) and of the sizes tested on the way to it (`tests.json`), and the
reports of the tests `ks` and `joint` of the examples which have them, so the
documentation states what the repository holds. It shows two figures per example, and a
third one for a report of the test `ks`, which `scripts/examples_figures.py` draws: `--check` holds that each of them exists and that
there is no other, and does not draw them again, since a figure is a simulation and the
bytes of an SVG depend on the version of matplotlib.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
PAGE = ROOT / "docs" / "examples.md"
FIGURES = ROOT / "docs" / "images" / "examples"
APP = "https://matthiaskoenig.github.io/efect/"
TREE = "https://github.com/matthiaskoenig/efect/tree/main/examples"
#: The threshold of the EFECT convergence point.
THRESHOLD = 0.075

INTRO = """\
<!-- Written by scripts/examples_doc.py from examples/: do not edit by hand. -->

# Examples

The repository holds {count} examples in [`examples/`]({tree}): the test cases of
[Sego et al. 2026](references.md#sego2026) from
[tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024) (MIT license) as SBML
models which carry their own randomness, its three cases of BioModels
([Malik-Sheriff et al. 2020](references.md#maliksheriff2020)) as BioModels serves them (`banerjee2008`, `liu2012` and `lo2005`, CC0), and two models of our own
(`immigration_death` and `dosing`, which shows an event in a stochastic simulation). The
model `chain` is the example model of tellurium ([Choi et al. 2018](references.md#choi2018)). Each
has its model `model.xml`, the EFECT report `efect_report.json` which the command line wrote,
and `tests.json`, the sample sizes tested on the way to it. Four of them also have the
reports of the [tests of distribution functions](#the-tests-of-distribution-functions). The
web application offers all of them: the name of an example opens it there.

The randomness of an example is either the firings of its reactions (the method `gillespie`,
[Gillespie 1976](references.md#gillespie1976); [Gillespie 1977](references.md#gillespie1977))
or a parameter or initial value which the model draws from a distribution (the SBML package
distrib, with the method `deterministic`). The three models of BioModels are models of rate
equations with amounts on the scale of concentrations: they run as models of particles with a
[system size](cli.md#system-size), see [The cases of BioModels](#the-cases-of-biomodels).

## Overview

Every example is compared at {times} times. The EFECT sample size is the size of the accepted
sample; its report holds half of it. The EFECT error is the mean and the standard deviation of
the error of two random halves of the accepted sample. The sizes are the ones of the default
[schedule](efect.md#the-search-for-the-sample-size): a pilot of 1000 replicates and the size
its test predicts.

| example | method | variables | EFECT sample size | EFECT error | sizes tested |
|---|---|---:|---:|---|---:|
"""

FIGURES_INTRO = """
## The examples

Every example has two figures. The first shows its first 1000 replicates over the time, for
every variable: the median, the band from the 5 % to the 95 % quantile and three single
replicates. The second shows the EFECT error of two random halves of the sample for every
size the modeler tested: its mean and its mean plus three standard deviations, which the
modeler compares with the threshold 0.075, and the law \\(1/\\sqrt{n}\\) through the last
test, by which the modeler predicts the size from its pilot. The size at which the point is
below the threshold is the EFECT sample size.

"""

OUTRO = """\
{distributions}## A model which is no SBML model

The examples above are SBML models, which efect simulates itself. The directory
[`examples/sde/`](https://github.com/matthiaskoenig/efect/tree/main/examples/sde)
has a model of another kind: the stochastic differential equations of an epidemic of
[Din et al. 2020](references.md#din2020), a case of the publication, simulated by the package
[sde-core](references.md#sdecore). efect tests its trajectories with the
same three tests. [External simulators](external.md#a-stochastic-differential-equation-with-sde-core)
shows the code and the results.

![The first 1000 replicates of the stochastic differential equations of Din et al. 2020 over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, I, Q and N](images/external/din2020-trajectories.svg){ .figure }

## Reproduce the reports

```bash
cargo build --release -p efect-cli
examples/reports.sh target/release/efect
```

writes the reports of every example with `efect modeler` and tests each as a curator with
another seed and the settings of the example. `uv run examples/build.py` writes the models
and the index from their Antimony text, and holds that the three models of BioModels are the
files BioModels serves (`--fetch` downloads them again).

## Differences to the publication

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative. Firing
  the net rate in reverse (`--negative-propensity reverse`) would run the reaction as the
  publication writes it, but as another process, with less noise ([Net rates](cli.md#net-rates)).
- `lorenz` draws its initial values from distributions. The publication runs it with a
  stochastic simulation, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not at the 100 to 2000 of the publication, which
  keeps a report of up to five variables at about a megabyte. The reports of `liu2012`
  (8 variables) and `lo2005` (34 variables) are 1.7 and 6.4 MB.
- The three models of BioModels run with a system size, and `liu2012` to another end, see
  below.

## The cases of BioModels

The publication tests three models of BioModels with a stochastic simulation. They are
examples here with the file BioModels serves, unchanged (`examples/build.py` holds its
SHA-256), and the README of each has its source, its licence and the reasons of its setup:

| example | model | variables, end | system size | negative propensity | the publication |
|---|---|---|---:|---|---|
| [`banerjee2008`](#banerjee2008) ([README]({tree}/banerjee2008)) | [Banerjee 2008](references.md#banerjee2008), immunotherapy, [MODEL2001130001](https://www.ebi.ac.uk/biomodels/MODEL2001130001) | `x`, `y`, `z` to 10 | 200 | `error` | the same variables and end, 1000 times |
| [`liu2012`](#liu2012) ([README]({tree}/liu2012)) | [Liu et al. 2012](references.md#liu2012), cell cycle, [MODEL2004140002](https://www.ebi.ac.uk/biomodels/MODEL2004140002) | the 8 species to 100 | 10 | `reverse` | the same variables to 1800, 1800 times |
| [`lo2005`](#lo2005) ([README]({tree}/lo2005)) | [Lo et al. 2005](references.md#lo2005), blood coagulation, [MODEL1805160001](https://www.ebi.ac.uk/biomodels/MODEL1805160001) | the 34 species to 1200 | 1e10 | `error` | the same variables and end, 1200 times |

All three are models of rate equations whose amounts are on the scale of concentrations:
`VIIa` of `lo2005` starts at 1e-10, `z` of `banerjee2008` at 0.005, `Mx` of `liu2012` at 6.4.
A firing of the method of Gillespie changes an amount by the stoichiometry of its reaction,
one whole particle, so as models of particles they end with the first firing which takes such
an amount below zero; the engine does not clamp it. They run with a
[system size](cli.md#system-size) `omega`, the particles which one unit of the amounts stands
for: an amount `x` is `omega * x` particles, the propensity of a reaction is `omega` times
its kinetic law at the values of the model, and a firing changes `x` by the stoichiometry
over `omega`. The model is not changed and every value stays in its units.

- **The system size is a choice of ours.** No model states one, and it sets the noise. Each
  example has the smallest system size for which its initial amounts are whole numbers of
  particles (1 particle of `z`, 5 of `Mz`, 1 of `VIIa`); every multiple runs too, with firings
  in proportion. A report is the report of the model with this system size, and a curator
  needs it like the method, since a report does not hold it.
- **What is exact.** The simulation is the exact one of the scaled process. For `lo2005`,
  whose laws are mass action of the first order or of the second order in two different
  species, this is the process of the particles. The laws of `banerjee2008` and `liu2012` are
  no mass action, so their propensities are defined by this rule and by nothing else.
- **`liu2012` fires its net rates in reverse**, which is an interpretation and not exact
  there: the file has one reaction per rate equation, whose law is a synthesis minus a
  degradation with both active at once, so the firings which cancel are left out and the
  noise is smaller than the one of a model with a reaction per process
  ([Net rates](cli.md#net-rates)).
- **`liu2012` ends at 100, not at 1800.** The file has no cell division, so the volume and
  the amounts grow exponentially (`X` reaches 2e12 at 1800) and the firings with them. The
  example ends before the volume has doubled.

The publication ran the three models as they are written, without a system size, with the
Gillespie integrator of libRoadRunner
([`code/sim_lib.py`](https://github.com/tjsego/ssr_project_2024/blob/main/code/sim_lib.py)):
a firing changes an amount like 0.005 by one whole unit there, and the amounts leave the
non-negative numbers. Those runs are not repeated, and their reports are not comparable with
the ones here.

## Cases of the publication which are not included

The publication also has cases of stochastic differential equations and of agent based
models. They are no SBML models of reactions and are not examples; their results can be
tested from files ([`efect test`](cli.md#test)).
"""


def number(value: float) -> str:
    """A float without a trailing `.0`, a large one with its power of ten (`1e10`)."""
    return f"{value:g}".replace("e+", "e")


def power_law(tests: list[dict]) -> tuple[float, float]:
    """The power law `a n^b` of the statistic over the sizes, of the schedule `pilot`.

    The law of the exponent -1/2 through the last test (`Modeler::power_law` of
    `crates/core/src/modeler.rs`).
    """
    last = tests[-1]
    return last["statistic"] * math.sqrt(last["size"]), -0.5


def distributions(name: str) -> dict[str, dict]:
    """The reports of the tests `ks` and `joint` of an example, which few examples have."""
    reports = {}
    for test in ("ks", "joint"):
        path = EXAMPLES / name / f"{test}_report.json"
        if path.is_file():
            reports[test] = json.loads(path.read_text())
            reports[test]["bytes"] = path.stat().st_size
    return reports


def figures(examples: list[dict]) -> set[str]:
    """The names of the files of the figures of the examples."""
    names = {
        f"{example['id']}-{kind}.svg"
        for example in examples
        for kind in ("trajectories", "error")
    }
    return names | {
        f"{example['id']}-edf.svg"
        for example in examples
        if "ks" in distributions(example["id"])
    }


DISTRIBUTIONS = """\
## The tests of distribution functions

The examples {names} also have the reports of the tests
[`ks` and `joint`](methods.md), `ks_report.json` and `joint_report.json`: of four examples
only, to keep the repository small. The sample size follows from the tolerance 0.05, the
level 0.05 and the number of distribution functions - of the test `ks` one per variable and
time, of the test `joint` one per direction and per cell without variance, after 1000
calibration replicates. A function is exact when its cell has at most 200 distinct values
and is stored at 200 quantiles otherwise. The difference of the halves is the largest
difference of a distribution function of the first and the second half of the sample, with
its p-value over all functions.

| example | test | sample size | functions | exact | difference of the halves | p-value | report [kB] |
|---|---|---:|---:|---:|---:|---:|---:|
{rows}
The figure of an example shows the functions of its report of the test `ks` at the last time.

{figures}
```bash
efect modeler examples/seir/model.xml --end 100 --steps 50 --test ks -r ks_report.json
efect curator ks_report.json examples/seir/model.xml
```

"""


def distributions_section(examples: list[dict]) -> str:
    """The section of the reports of the tests `ks` and `joint`."""
    rows, shown, names = [], [], []
    for example in examples:
        name = example["id"]
        reports = distributions(name)
        if not reports:
            continue
        names.append(f"[`{name}`](#{name})")
        for test, report in reports.items():
            functions = (
                report["distributions"]
                if test == "ks"
                else report["projections"] + report["constants"]
            )
            if sum(functions[0]["counts"]) != report["sampleSize"]:
                raise SystemExit(
                    f"the report of the test {test} of {name} is not whole"
                )
            halves = report["halves"]
            rows.append(
                f"| `{name}` | `{test}` | {report['sampleSize']} | {len(functions)} "
                f"| {sum(f['exact'] for f in functions)} | {halves['statistic']:.4f} "
                f"| {halves['pValue']:.3f} | {report['bytes'] / 1000:.0f} |\n"
            )
        if "ks" in reports:
            variables = ", ".join(example["variables"])
            shown.append(
                f"![The empirical distribution functions of {variables} of the report "
                f"of the test ks of {name} at the time {number(example['end'])}]"
                f"(images/examples/{name}-edf.svg){{ .figure }}\n"
            )
    if not rows:
        return ""
    return DISTRIBUTIONS.format(
        names=", ".join(names), rows="".join(rows), figures="".join(shown)
    )


def page() -> str:
    """The text of the page."""
    examples = json.loads((EXAMPLES / "index.json").read_text())["examples"]
    steps = {example["steps"] + 1 for example in examples}
    times = " or ".join(str(n) for n in sorted(steps))
    parts = [
        INTRO.format(
            count=len(examples),
            times=times,
            tree=TREE,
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
        law = power_law(tests)
        options = " ".join(f"-v {v}" for v in example["variables"])
        method = "" if example["method"] == "gillespie" else " --method deterministic"
        seed = "" if example["seed"] == 0 else f" --seed {example['seed']}"
        # the setting of the run which a curator needs too, named where it is not the default
        negative = example.get("negative_propensity", "error")
        setting = ""
        if "system_size" in example:
            size = number(example["system_size"])
            method += f" --system-size {size}"
            setting += f", system size {size}"
        if negative != "error":
            method += f" --negative-propensity {negative}"
            setting += f", negative propensity `{negative}`"
        readme = ""
        if "seed_note" in example:
            note = example["seed_note"]
            for test in ("ks", "joint"):
                note = note.replace(f" {test} ", f" `{test}` ")
            readme = f"- {note}\n"
        if (EXAMPLES / name / "README.md").is_file():
            readme += (
                f"- The [README of the example]({TREE}/{name}) has its source, its "
                f"licence and the reasons of its setup.\n"
            )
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
            f"{readme}"
            f"- [Open it in the web application]({APP}?example={name}).\n\n"
            f"![The first 1000 replicates of {name} over the time: the median, the "
            f"band from the 5 % to the 95 % quantile and three single replicates of "
            f"{variables.replace('`', '')}](images/examples/{name}-trajectories.svg)"
            f"{{ .figure }}\n"
            f"![The EFECT error of {name} over the sample sizes {sizes}, with the "
            f"threshold {THRESHOLD} and the power law of exponent {law[1]:.2f}]"
            f"(images/examples/{name}-error.svg){{ .figure }}\n\n"
            f"```bash\n"
            f"efect modeler examples/{name}/model.xml{method} "
            f"--end {number(example['end'])} --steps {example['steps']}{seed} {options}\n"
            f"```\n\n"
        )
    parts.append(FIGURES_INTRO)
    parts.extend(details)
    outro = OUTRO.replace("{distributions}", distributions_section(examples))
    parts.append(outro.replace("{tree}", TREE))
    return "".join(parts)


def main() -> None:
    """Writes the page, or checks it with `--check`."""
    text = page()
    if "--check" in sys.argv[1:]:
        if not PAGE.exists() or PAGE.read_text() != text:
            raise SystemExit(
                "docs/examples.md is stale: python scripts/examples_doc.py"
            )
        examples = json.loads((EXAMPLES / "index.json").read_text())["examples"]
        drawn = {path.name for path in FIGURES.glob("*.svg")}
        if drawn != figures(examples):
            different = sorted(drawn ^ figures(examples))
            raise SystemExit(
                f"docs/images/examples: {', '.join(different)} missing or left over: "
                "uv run scripts/examples_figures.py"
            )
    else:
        PAGE.write_text(text)


if __name__ == "__main__":
    main()
