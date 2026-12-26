# efect: design and implementation plan

Status: first version implemented. This document is the design the first version was built
from, followed by the plan and its state.

## Intent

Stochastic simulations give other numbers on every run, so "the same result" has to mean
"the same distributions". EFECT (Empirical Characteristic Function Equality Convergence
Test, [Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)) makes this testable:
a modeler finds the sample size at which the results of a model are reproducible and
publishes an EFECT report, and a curator tests an independent sample against that report.
The reference implementation, [libSSR](https://github.com/tjsego/libSSR), is a Python
library which analyses results of simulations a user runs elsewhere.

`efect` does the whole workflow for SBML models in one tool: it simulates the replicates
with [sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core) and analyses them, on
the command line, from Python and in a browser with no server. It belongs to the family of
[fbc-core](https://github.com/matthiaskoenig/fbc-core) with [runfrog.de](https://runfrog.de)
(FROG reports of constraint based models) and [petab.de](https://petab.de).

## Goals

- The EFECT analysis as a Rust library with no dependency on a simulator: ECF, EFECT error,
  test for reproducibility, convergence point, report, test of a curator.
- Reports which libSSR reads and the reading of reports which libSSR writes.
- Replicates of SBML models from sbmlsim-core: the stochastic simulation algorithm of
  Gillespie, and deterministic simulations of models which draw parameters or initial
  values from distributions (SBML package distrib).
- Results which do not depend on the number of threads or workers: the replicate `i` is a
  function of the seed and `i`.
- High performance: a model is compiled once, replicates run on every core, and the test
  for reproducibility is linear in the size of the sample.
- A command line `efect`, a Python package `efect`, a WebAssembly module with a JavaScript
  wrapper, and a web application.
- The test cases of the paper as examples with their reports.

## Non-goals

- Simulators other than sbmlsim-core. Their results are analysed from arrays (Python,
  JavaScript) and files (command line), not run.
- Stochastic differential equations and agent based models, which the paper also tests.
- Statistics beyond the paper: no other distances, no other tests.

## Anti-goals

- A report which looks reproducible because the curator repeated the replicates of the
  modeler. The curator of the tools defaults to another seed.
- A stochastic simulation which silently gives numbers for a model it has no meaning for.
  The engine refuses a negative propensity and a negative amount; `efect` reports that.
  Firing a negative kinetic law in reverse is a setting a user asks for by name
  (`negative_propensity`), never a default, and every interface says what it simulates.

## Approaches

1. **Wrap libSSR.** A web interface would need a Python runtime in the browser (Pyodide
   with numba does not work), and the simulations would stay outside. Rejected.
2. **Analysis in Rust, simulation left to the caller everywhere.** Small, but the user asked
   for the scans of sbmlsim-core, and the value of the tool is the one step from a model to
   a report.
3. **Analysis in Rust, simulation with sbmlsim-core, glued per platform (chosen).** The
   analysis crate knows a `Source` of replicates and nothing of SBML. The native tools use
   the batch workers of sbmlsim-core. The browser cannot use them (no threads without cross
   origin isolation), so the page runs the WebAssembly engine of sbmlsim-core in a pool of
   workers and the analysis module in a worker of its own.

sbmlsim-core had no stochastic simulation. It was added there first
(`docs/plans/ssa.md` in sbmlsim-core).

## Design

### Crates

| crate | content |
|---|---|
| `efect-core` | the analysis: `Sample`, `ecf`, `reproducibility`, `Modeler`, `EfectReport`, `curator`, `fit`; feature `parallel` (rayon) |
| `efect-sim` | `Simulator`: replicates of an SBML model with sbmlsim-core, a `Source` |
| `efect-cli` | the binary `efect` |
| `efect-python` | the extension module of the Python package `efect` (PyO3, maturin) |
| `efect-wasm` | `efect.wasm` for `wasm32-unknown-unknown`: the analysis behind a C ABI of JSON requests with numbers |

`js/` is the npm package `efect` (wrapper and module), `web/` the application.

### Sample

A sample holds, for each time and variable (a cell), the values of all replicates as one
contiguous column. Every part of the analysis works on a cell, so cells are the unit of
parallel work and of memory access. Replicates are appended; a sample grows.

### ECF and EFECT error

The ECF of a cell is evaluated at `count` (100) evenly spaced values of the transform
variable from 0 to `2 pi periods / stdev` (5 periods, as libSSR; the paper names 3). A cell
without variance has the final value 1. Every value needs the powers of one complex number
`exp(i x dt)`, so an evaluation is one sine and cosine per value and a rotation per point
instead of a sine and cosine per point. The EFECT error of two samples is the largest
distance of their ECFs over all points, times and variables.

### Test for reproducibility

A sample of the size `2N` is split at random into halves; the EFECT error of the halves is
one evaluation. Evaluations are added in increments of 100 until the mean changes by less
than the tolerance relative to the mean. The evaluation rows `exp(i x_j t_k)` of a cell do
not depend on the split, so they are computed once per increment and each split only sums
them. The halves of an increment are summed in groups of eight: which halves of a group hold
a replicate is one byte, one of 256 cases, and the row of the replicate is added once to the
sum of its case (a bucket) instead of once to each of the four halves which hold it on
average. The sum of a half is the sum of the buckets with its bit, and the other half is the
total minus that sum. The evaluations are summed in tiles of four, so that the buckets stay
in the cache of a core, and the rows of a tile continue the powers of the tile before. The
rows are evaluated for four replicates at once, with the vectors of AVX2 where the CPU has
them (chosen at run time) and of simd128 in WebAssembly; every number is computed by the
same operations in the same order with and without them, so no bit of a result depends on
the CPU.

Cells run in parallel, and the halves of an increment are derived from the seed and the
index of the increment, so the result does not depend on the threads. For the same reason a sample
is tested in parts: the evaluations of an increment are the largest ones of samples of the
same replicates with a part of the times each (`increment_errors`, `Sampler`). A page holds
such parts in its workers, which have no shared memory.

The domain of the ECFs of a cell is the one of the standard deviation of all its values,
the same for every split, as in libSSR.

`docs/performance.md` has the time of the stages of a run, before and after these
optimizations.

### Modeler

`Modeler` is a state machine which does no simulation: it names the next size, tests a
sample of that size and decides. Sizes start at 100 and double. With three sizes the
statistic `mean + 3 stdev` is fitted by a power law `a n^b`, and the next size is the one
the law predicts for the threshold with a margin of 10 %, between 1.25 and 8 times the last
size, so the search ends close above the smallest reproducible size in few tests. A
sample is accepted when the statistic is below 0.075. The same state machine runs native
(`modeler::run` with a `Source`) and in the browser (the page simulates between tests).

Results are rounded to 6 significant figures before the analysis, which makes a report
independent of the last bits of a platform.

### Report

`EfectReport` is the report of libSSR: variables, times, the sample size (half the tested
sample), the ECFs of the first half with their final values, mean and standard deviation of
the EFECT error, significant figures, level and version 0. It is written and read in the
JSON of libSSR, whose time keys are the text of a Python float.

### Curator

The curator takes a sample of twice the reported size of the reported variables and times,
runs its own test for reproducibility, draws a random half, evaluates its ECFs on the grid
of the report and takes the largest distance to the reported ECFs. The p-value is the bound
of Chebyshev for an unknown mean and variance, as `pvals` of libSSR; the report is
reproduced when it is not below the significance level 0.05.

### Simulation

`Simulator` loads a model once, prepares one request (times, selections, method, seed) and
simulates the replicate `i` as the point `i` of that request on a pool of engine instances.
sbmlsim-core derives the seed of a point from the seed of the request, for the firings of
Gillespie and for the draws of distributions alike.

The setup of a simulator (`efect_sim::Setup`) is the method, the variables, the times, the
seed, values set before the initialization and `negative_propensity`: what the method of
Gillespie does with a kinetic law which is negative. `error`, the default, fails the
replicate. `reverse` fires the reaction in its reverse direction with the absolute value of
the law as its propensity, which runs a model that writes a reversible reaction as one net
rate. It is the process of that net rate; it is the process of the reversible reaction only
where the law is forward minus backward mass action and one of the two directions vanishes,
and has less noise elsewhere. The setting is in every interface which takes a setup:
`--negative-propensity` of `efect modeler`, `curator` and `simulate`,
`Simulator(negative_propensity=...)` of Python, the option *Fire a negative kinetic law in
reverse* of the page (shown for the method of Gillespie) and `negative_propensity` of an
entry of `examples/index.json`. An EFECT report is the one of libSSR and holds no setup, so a
curator gives the setting of the modeler as they give the method.

The events of a model execute in a simulation of Gillespie with the rules of a
deterministic one. Draws of distrib are drawn in initial assignments and in event
assignments.

In the browser a page does the same with the JavaScript package of sbmlsim-core:
`simulatePrepared(plan, [], i)` in a pool of workers.

### Interfaces

- Command line: `efect modeler`, `curator`, `simulate`, `test`, `compare`, `validate`. The
  exit code is 0 for yes, 1 for a test which answers no, 2 for an error.
- Python: `efect.Simulator`, `efect.modeler`, `efect.compare`, `efect.Sample`,
  `efect.EfectReport` and the functions of the analysis on numpy arrays, so the results of
  any simulator are analysed. See `docs/python.md`.
- WebAssembly: `allocate`, `call(request, data)`, `deallocate`; samples and workflows live
  in the module behind handles. See `js/efect.mjs`.
- Web: `docs/web.md`.
- Throughput: `Simulator::throughput` counts the replicates, the values, the firings of the
  method of Gillespie (the steps the engine reports) and the seconds of the compilation and
  of the simulations. The command line prints it after a run and in `--json`, Python has
  `Simulator.throughput`, the page shows it with the times of its own stages.

## First version: limits

- The method of Gillespie of sbmlsim-core is not released. The crates depend on the commit
  `1dfb30a9` of its branch `feat/ssa-events` (`Cargo.toml`), which becomes sbmlsim-core
  0.107.0. The web application depends on a snapshot of the npm package of that commit in a
  local directory (`web/package.json`, `docs/web.md`), so it builds only where that
  directory is and is not part of the CI. Both become the release once sbmlsim-core 0.107.0
  exists.
- What the method of Gillespie of sbmlsim-core simulates since that commit: the events of a
  model (triggers of the state, and triggers which compare the time with a value), draws of
  distrib in event assignments, and, on request, a negative kinetic law as a firing in
  reverse. It evaluates only the propensities a firing changes, which is faster
  (`docs/performance.md`); the reports of the 13 examples of the first version, written
  again with it, are the same files to the bit.
- What it refuses: rate rules, algebraic rules, delays, kinetic laws which depend on the
  time, and a trigger which reads the time other than by a comparison with a value. A
  negative propensity (by default) and a negative amount end a run; nothing is clamped.
- The three BioModels cases of the paper (Liu2012 `MODEL2004140002`, Lo2005
  `MODEL1805160001`, Banerjee2008 `MODEL2001130001`) are not included. They are models of
  rate equations whose amounts are on the scale of concentrations (`VII` starts at 1e-8, `z`
  at 0.005, `Mx` at 6.4), and a firing changes an amount by one whole particle, so the first
  firing which consumes such a species takes it below zero:

  | case | `negative_propensity: error` | `reverse` |
  |---|---|---|
  | Liu2012 | `the propensity of the reaction reaction_for_Y is -6.000923076923076` (t = 0.2756) | `the reaction reaction_for_Mx_consumption takes the amount of Mx from 0.40000000000000036 to -0.5999999999999996` (t = 1.537) |
  | Lo2005 | `the reaction R01_forward takes the amount of VII from 0.00000001 to -0.99999999` (t = 3.449) | the same |
  | Banerjee2008 | `the reaction Removal_of_the_interleukin_production takes the amount of z from 0.005 to -0.995` (t = 1.575) | the same |

  (`efect simulate`, seed 0, replicate 0, the variables and the end of the paper, 51 times.)
  Firing in reverse does not help: it is no matter of the sign of a law. What is needed is a
  conversion to particle numbers with a system size `omega`: amounts times `omega`, and
  every law `v(x)` as `omega * v(x / omega)`. The models do not state the size, and it sets
  the noise, so the converted model would be one of ours. The models are not bent; a
  conversion as a tool of its own is open (step 11). The paper ran them with another
  simulator, the Gillespie integrator of libRoadRunner, which simulates them as written,
  with amounts which leave the non-negative whole numbers. `docs/examples.md` states the
  same for a reader of the documentation.
- The examples compare at 51 times instead of the 1001 of the paper.
- The stochastic differential equation and agent based cases of the paper are not included.
- Nothing is published: no crate, wheel, npm package or site.

## Implementation plan

1. Done - `efect-core`: sample, ECF, error, test for reproducibility, fit, modeler, report,
   curator, CSV, with unit tests.
2. Done - `efect-sim` on the batch workers of sbmlsim-core, tests on the examples.
3. Done - `efect-cli` with end to end tests.
4. Done - `efect-wasm` and `js/` with tests in Node.
5. Done - `examples/`: 13 models from the paper with reports written by the command line,
   and `dosing`, a model with an event in a simulation of Gillespie.
6. Done - `efect-python` with the validation against libSSR (`python/tests`).
7. Done - `web/`: modeler and curator in the browser, the analysis in parts of the times on
   all cores.
8. Done - the documentation site (`zensical.toml`, `docs/`), built with the web application
   into one directory by `scripts/site.sh`; the measurements of the stages
   (`docs/performance.md`) and the throughput of a run in the page, the command line and
   Python.
9. Open - switch the dependency to the release of sbmlsim-core, CI of the web application
   (the workflow in `.github/workflows/ci.yml` is written for that state), releases to PyPI
   and npm, deployment of the site in the CI.
10. Done - events in the method of Gillespie and the propensities of the changed reactions
   only (sbmlsim-core), with the setting `negative_propensity` in every interface.
11. Open - a benchmark against libSSR, the examples at the 1001 times of the paper, tau
   leaping, and a conversion of a model of rate equations to particle numbers with a system
   size, which the three BioModels cases of the paper need.

## Acceptance

- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo fmt --check`, `npm test` in `js/`, `pytest` and the tests of `web/` pass.
- ECF, final value, distance, p-value and report agree with libSSR.
- Every example reaches its convergence point, and a curator with another seed reproduces
  its report.
