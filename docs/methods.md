# The three tests

efect compares two samples of a model with one of three tests. This page defines the terms
which the other pages use, compares the tests and helps to choose one. Each test has a page
of its own with its mathematics: [EFECT](efect.md), [Distribution functions](ks.md) and
[Whole trajectories](joint.md). What was measured of them is on the page
[Validation](validation.md).

## Vocabulary

A run has three independent choices. Each has one name in the command line, in Python, in
JavaScript, in the web application and in the reports.

| name | values | what it chooses |
|---|---|---|
| `method` | `gillespie`, `deterministic` | how a replicate is simulated |
| `test` | `efect`, `ks`, `joint` | how two samples are compared |
| `schedule` | `pilot`, `doubling` | how the modeler of the test `efect` finds its sample size |

A *replicate* is one run of the simulation. A *sample* of the size \(n\) has \(n\)
independent replicates. A *cell* is a pair of a time and a variable: with \(T\) times and
\(V\) variables a sample has \(n\) values of each of the \(M = T V\) cells.

With every test a modeler simulates a sample and publishes a *report* of it. A curator
simulates the model again and tests whether the new sample reproduces the report.

## The tests compared

| | `efect` | `ks` | `joint` |
|---|---|---|---|
| compares | the empirical characteristic function of every cell | the empirical distribution function of every cell | the distribution of whole replicates, through random projections |
| sees a difference of one cell | yes | yes, at every value of the variable | yes, more or less well than `ks` by the dependence of the cells |
| sees a difference of the dependence between times or variables | no | no | yes |
| sample size of the modeler | searched: the size at which two halves agree | from the tolerance and the number of cells, before any simulation | as `ks`, plus the calibration replicates |
| p-value of the curator | a bound of the inequality of Chebyshev, conservative | exact, per cell, adjusted over the cells | exact, per direction, adjusted over the directions |
| report | the one of [libSSR](references.md#libssr), which other tools read | of efect | of efect |
| size of the report | grows with the cells | grows with the cells, smaller | nearly the same for every model |

The page [Validation](validation.md) has the measured numbers of every row: the replicates,
the size of the report, and how often a curator of the same model and of a changed model is
rejected.

## Which test

- `efect` is the default. Take it to publish a report which libSSR and the tools built on
  it read, and for the criterion of the publication of EFECT
  ([Sego et al. 2026](references.md#sego2026)).
- Take `ks` for a second, independent statement on the same question with a third of the
  replicates. Its sample size follows from a tolerance you choose, its p-values are exact,
  and a rejection names the variable and the time. In the validation it rejected a slightly
  changed parameter far more often than the test `efect`.
- Take `joint` when the dependence between the cells matters: the per-cell tests accept a
  sample whose cells have the right distributions and whose trajectories are wrong. In the
  validation it rejected a changed parameter at least as often as the test `ks`. For a
  difference in a single cell it was weaker or stronger than `ks`, depending on the
  dependence of the cells. A rejection names directions and no variable, so run it in
  addition to a per-cell test.

The tests are independent of each other. A modeler who wants more than one report runs the
modeler once per test; the replicates of a seed are the same in every run.
