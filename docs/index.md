# efect

[![ci](https://github.com/matthiaskoenig/efect/actions/workflows/ci.yml/badge.svg)](https://github.com/matthiaskoenig/efect/actions/workflows/ci.yml)
[![documentation](https://img.shields.io/badge/documentation-efect-blue.svg)](https://matthiaskoenig.github.io/efect/docs/)
[![PyPI](https://img.shields.io/pypi/v/efect.svg?logo=pypi&logoColor=white&label=PyPI)](https://pypi.org/project/efect/)
[![python](https://img.shields.io/pypi/pyversions/efect.svg?logo=python&logoColor=white&label=python)](https://pypi.org/project/efect/)
[![npm](https://img.shields.io/npm/v/efect-core.svg?logo=npm&logoColor=white&label=npm)](https://www.npmjs.com/package/efect-core)
[![web application](https://img.shields.io/badge/web%20application-run%20in%20the%20browser-brightgreen.svg)](https://matthiaskoenig.github.io/efect/)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/matthiaskoenig/efect/blob/main/LICENSE)
[![DOI](https://img.shields.io/badge/DOI-10.1038%2Fs44260--026--00094--y-blue.svg)](https://doi.org/10.1038/s44260-026-00094-y)

`efect` tests whether the results of a stochastic simulation of an SBML model are
reproducible, with EFECT, the Empirical Characteristic Function Equality Convergence Test of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y).

[**Open the web application**](https://matthiaskoenig.github.io/efect/){ .md-button .md-button--primary }
[The method](efect.md){ .md-button }

A stochastic simulation gives other numbers on every run, so "the same result" has to mean
"the same distributions". EFECT makes that testable. It compares two samples of results
through their empirical characteristic functions: the EFECT error is the largest distance of
these functions over every variable and every time.

## Two roles

- A **modeler** simulates replicates of a model until two random halves of the sample agree
  (the EFECT error of the halves, mean plus three standard deviations, is below 0.075) and
  publishes an **EFECT report**: the characteristic functions of one half, with the sample
  size.
- A **curator** simulates a sample of their own, of twice the reported size, and tests whether
  it reproduces the report.

EFECT is one of [three tests](methods.md). The test `ks` compares the distribution function
of every variable at every time, with a sample size which follows from a tolerance and with
exact p-values, and the test `joint` compares whole replicates and sees a difference in the
dependence between times and variables. [Validation](validation.md) has the measurements of
all three.

`efect` does both in one step from a model: it simulates the replicates with
[sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core), with the stochastic simulation
algorithm of Gillespie or with differential equations of a model which draws parameters or
initial values from distributions (the SBML package distrib), and analyses them.

## Four ways to use it

| | |
|---|---|
| [The web application](in-the-browser.md) | Modeler and curator in a browser, with no server: nothing you open leaves your machine. |
| [The command line](cli.md) | `efect modeler model.xml` and `efect curator report.json model.xml`. |
| [The Python package](python.md) | The same workflows, and the analysis of the results of any simulator from numpy arrays. |
| [The JavaScript module](javascript.md) | The analysis as a WebAssembly module, for a page or Node. |

All four run the same Rust code. The same seed gives the same replicates, the same tests and
the same report; a native build and the WebAssembly module differ in the last bits of their
sines and cosines only.

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50
examples/immigration_death/model.xml: 1 variables at 51 times
     size        mean       stdev   statistic   evals
     1000    0.183521    0.016280    0.232361     500
    10176    0.058173    0.005572    0.074890     400  accepted
reproducible: EFECT sample size 10176, EFECT error 0.058173 +- 0.005572 (0.2 s)
report: efect_report.json
```

## Where it comes from

- The publication: Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and
  reproducible stochastic simulations across disciplines. npj Complexity (2026).
  <https://doi.org/10.1038/s44260-026-00094-y>
- [tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024): the repository of the
  publication, with the original code of EFECT and its test cases. The
  [examples](examples.md) of `efect` are taken from it.
- [tjsego/libSSR](https://github.com/tjsego/libSSR): the Python library of the publication
  and the reference implementation. `efect` reads and writes its reports and is validated
  against its numbers; [The EFECT method](efect.md) lists the differences.
- [matthiaskoenig/sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core): the
  simulation engine.
- [matthiaskoenig/efect](https://github.com/matthiaskoenig/efect): this project (MIT).

`efect` belongs to the family of [fbc-core](https://github.com/matthiaskoenig/fbc-core) with
[runfrog.de](https://runfrog.de), the FROG reports of constraint based models.
