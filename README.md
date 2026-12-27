# efect

[![ci](https://github.com/matthiaskoenig/efect/actions/workflows/ci.yml/badge.svg)](https://github.com/matthiaskoenig/efect/actions/workflows/ci.yml)
[![documentation](https://img.shields.io/badge/documentation-efect-blue.svg)](https://matthiaskoenig.github.io/efect/docs/)
[![PyPI](https://img.shields.io/pypi/v/efect.svg?logo=pypi&logoColor=white&label=PyPI)](https://pypi.org/project/efect/)
[![python](https://img.shields.io/pypi/pyversions/efect.svg?logo=python&logoColor=white&label=python)](https://pypi.org/project/efect/)
[![npm](https://img.shields.io/npm/v/efect-core.svg?logo=npm&logoColor=white&label=npm)](https://www.npmjs.com/package/efect-core)
[![web application](https://img.shields.io/badge/web%20application-run%20in%20the%20browser-brightgreen.svg)](https://matthiaskoenig.github.io/efect/)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/matthiaskoenig/efect/blob/main/LICENSE)
[![DOI](https://img.shields.io/badge/DOI-10.1038%2Fs44260--026--00094--y-blue.svg)](https://doi.org/10.1038/s44260-026-00094-y)

Reproducibility of stochastic simulations of SBML models with EFECT, the Empirical
Characteristic Function Equality Convergence Test
([Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)).

A stochastic simulation gives other numbers on every run. Its results are reproducible when
their distributions are. `efect` covers both sides of that:

- A **modeler** simulates replicates of a model until two halves of the sample agree
  (EFECT error: mean plus three standard deviations below 0.075) and publishes an **EFECT
  report**.
- A **curator** simulates a sample of their own and tests it against the report.

- **Web application**: <https://matthiaskoenig.github.io/efect/> runs both in the browser,
  with no server behind it.
- **Documentation**: <https://matthiaskoenig.github.io/efect/docs/> has the method with its
  mathematics, a walk through the web application, the command line, Python, JavaScript, the
  examples and the performance.

The analysis is written in Rust. The replicates come from
[sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core): the stochastic simulation
algorithm of Gillespie, with the events of a model, or deterministic simulations of models
which draw from distributions (SBML distrib). The reports are the JSON of
[libSSR](https://github.com/tjsego/libSSR), the reference implementation.

> First version. Its limits are in
> [dev/efect.md](https://github.com/matthiaskoenig/efect/blob/main/dev/efect.md).

## Command line

```console
$ efect modeler examples/seir/model.xml --end 100 --steps 50
examples/seir/model.xml: 5 variables at 51 times
     size        mean       stdev   statistic   evals
      100    0.627550    0.049035    0.774653     200
      200    0.443922    0.034316    0.546871     400
      400    0.313479    0.021842    0.379006     700
     3200    0.111365    0.008022    0.135430     300
    11294    0.059038    0.004227    0.071718     200  accepted
reproducible: EFECT sample size 11294, EFECT error 0.059038 +- 0.004227 (4.2 s)
report: efect_report.json
simulated: 11,294 replicates, 3,054 per second on 20 threads, 2,879,970 values
firings:   1,161,334,310, 314,055,016 per second
time:      compile 0.00 s, simulation 3.70 s, analysis 0.54 s

$ efect curator efect_report.json examples/seir/model.xml
reported:  sample size 5647, EFECT error 0.059038 +- 0.004227
curator:   sample size 11294, EFECT error 0.059202 +- 0.004304 (500 evaluations)
compared:  EFECT error 0.056666 (largest for E at the time 6)
p-value:   1.000000 at the significance level 0.05
reproduced
simulated: 11,294 replicates, 2,861 per second on 20 threads, 2,879,970 values
firings:   1,161,736,468, 294,320,105 per second
time:      compile 0.00 s, simulation 3.95 s, analysis 0.75 s
```

`efect curator report.json --sample sample.csv` tests the results of another simulator,
`efect simulate`, `efect test`, `efect compare` and `efect validate` do the single steps.
The exit code is 0 for yes, 1 for a test which answers no and 2 for an error.

A kinetic law which becomes negative ends a simulation of Gillespie with an error.
`--negative-propensity reverse` fires such a reaction in its reverse direction instead, for a
model which writes a reversible reaction as one net rate; this is exact only when the net law
is forward minus backward mass action and one of the two directions vanishes
([Net rates](https://matthiaskoenig.github.io/efect/docs/cli/#net-rates)).
`--system-size N` runs a model of rate equations, whose amounts are on the scale of
concentrations, as a model of particles: a value `x` of the model stands for `N * x`
particles, and every value stays in the units of the model
([System size](https://matthiaskoenig.github.io/efect/docs/cli/#system-size)). A curator
uses both settings of the modeler.

## Python

```python
import efect

simulator = efect.Simulator(open("model.xml").read(), times=[0, 10, 20, 50])
outcome = efect.modeler(simulator)
outcome.report.write("efect_report.json")
```

See [Python](https://matthiaskoenig.github.io/efect/docs/python/); the functions take numpy
arrays, so the results of any simulator are analysed.

## Browser

`js/` is the analysis as a WebAssembly module with a JavaScript wrapper
([JavaScript](https://matthiaskoenig.github.io/efect/docs/javascript/)), `web/` the
application which runs modeler and curator in a page with no server
([how to use it](https://matthiaskoenig.github.io/efect/docs/in-the-browser/),
[how it is built](https://github.com/matthiaskoenig/efect/blob/main/dev/web.md)).

## Repository

| path | content |
|---|---|
| `crates/core` | the EFECT analysis |
| `crates/sim` | replicates of SBML models with sbmlsim-core |
| `crates/cli` | the command line `efect` |
| `crates/python`, `python/` | the Python package |
| `crates/wasm`, `js/` | the WebAssembly module and its wrapper |
| `web/` | the web application |
| `examples/` | the models of the paper, its three cases of BioModels and two models of our own, with their reports |
| `docs/`, `zensical.toml` | the documentation site |
| `dev/` | the design and plan, the developer notes of the web application |
| `release-notes/`, `CONTRIBUTING.md` | the notes of the releases, how a release is made |
| `scripts/` | the build of the site, the page of the examples, the figures of the documentation, the crates of `THIRD_PARTY.md`, the check of a release |

## Development

```console
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
node js/build.mjs && (cd js && npm test)
```

The documentation is built with [zensical](https://zensical.org) (`pip install zensical`):
`zensical serve` shows it while it is written, `zensical build --clean --strict` builds it
into `site/`. `scripts/site.sh` builds the web application and the documentation into one
directory, as they are served. The generated parts of the documentation:

| what | written by |
|---|---|
| `docs/examples.md` | `python3 scripts/examples_doc.py` from `examples/` |
| the figures of the examples, `docs/images/examples/` | `uv run scripts/examples_figures.py --efect target/release/efect`, which simulates every example |
| the tables of `docs/performance.md` and its figures, `docs/images/performance/` | `uv run scripts/performance_doc.py` from the measurements in `docs/data/performance.json` |
| the images of `docs/in-the-browser.md` | `web/scripts/doc-screenshots.mjs` |

`--check` of the two `*_doc.py` scripts, which the CI runs, fails on a stale page or table and
on a missing figure. [Performance](https://matthiaskoenig.github.io/efect/docs/performance/)
says how the stages of a run are measured.

## License

MIT. The examples are from <https://github.com/tjsego/ssr_project_2024> (MIT), the
repository of the publication; [libSSR](https://github.com/tjsego/libSSR) is its reference
implementation. The models of the examples `banerjee2008`, `liu2012` and `lo2005` are the
files of [BioModels](https://www.ebi.ac.uk/biomodels/) (CC0), unchanged.

The wheels and the command line link the native engine of sbmlsim-core statically, with
SUNDIALS and a port of AMD of SuiteSparse (BSD-3-Clause).
[THIRD_PARTY.md](https://github.com/matthiaskoenig/efect/blob/main/THIRD_PARTY.md) has the
notices and license texts of the third-party code, and the wheels, the source distribution
and the archives of the command line carry it. The npm package `efect-core` is the analysis
alone and contains none of it.

## Citation

Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and reproducible stochastic
simulations across disciplines. npj Complexity (2026).
<https://doi.org/10.1038/s44260-026-00094-y>
