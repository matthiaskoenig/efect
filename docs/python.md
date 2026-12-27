# Python

With the Python package `efect` you simulate the replicates of an SBML model, test them for
reproducibility, write a report and test a sample against a report. It also analyses the
results of any other simulator. Samples and reports are arrays of numpy
([Harris et al. 2020](references.md#harris2020)), which is the only dependency.

## Install

```bash
pip install efect
```

[efect on PyPI](https://pypi.org/project/efect/) needs Python 3.12 or newer. It has a
wheel for Linux (x86_64 and aarch64), macOS (Apple silicon and Intel) and Windows
(x86_64), and numpy is installed with it. The command line is a separate binary
([Command line](cli.md#install)).

The examples run from the root of the repository, in their order. The test suite runs them
(`python/tests/test_docs.py`), so the output is the one printed here.

## Samples

A sample holds one value per replicate, simulation time and variable. Every array of values
has the shape `(replicates, times, variables)`:

```python
>>> import numpy as np
>>> import efect
>>> sample = efect.Sample(["A", "B"], [0.0, 1.0, 2.0])
>>> sample.push(np.random.default_rng(0).normal(size=(500, 3, 2)))
>>> sample
Sample(size=500, times=3, variables=['A', 'B'])
>>> sample.values().shape
(500, 3, 2)

```

`Sample.from_array(values, variables, times)` builds a sample in one call.
`Sample.from_csv(path)` and `sample.to_csv(path)` read and write the CSV of the command line
(`replicate,time,<variables>`), and `sample.subsample(start, stop)` gives a part.

## Modeler

A modeler grows a sample until it is reproducible and publishes its report with the model.
A `Simulator` simulates the replicates of an SBML model with [sbmlsim-core](references.md#sbmlsimcore),
by the method `"gillespie"` (the default, [Gillespie 1976](references.md#gillespie1976);
[Gillespie 1977](references.md#gillespie1977)) or `"deterministic"`, for a model whose initial assignments draw from
distributions. The replicate of an index has the same values in every call.

```python
>>> simulator = efect.Simulator(
...     "examples/immigration_death/model.xml", times=np.linspace(0, 50, 11)
... )
>>> simulator
Simulator(times=11, variables=['X'])
>>> simulator.replicates(0, 3).shape
(3, 11, 1)

```

`modeler` runs the test `efect` by default: it tests the sample at increasing sizes until
one is accepted at the [convergence point](efect.md#the-convergence-point). With the default
schedule `pilot` the first size is 1000 replicates, and its test predicts the size to test
next ([the schedule `pilot`](efect.md#the-schedule-pilot)). `progress` receives the test of
every size.

```python
>>> def progress(test):
...     print(test.size, round(test.statistic, 4), test.accepted)
>>> outcome = efect.modeler(simulator, progress=progress)
1000 0.2131 False
8558 0.0738 True
>>> outcome
ModelerOutcome(accepted=True, size=8558, tests=2)

```

`schedule="doubling"` tests the sizes 100, 200 and 400 and then the ones a fitted power law
predicts ([the schedule `doubling`](efect.md#the-schedule-doubling)).

```python
>>> doubling = efect.modeler(simulator, schedule="doubling")
>>> [test.size for test in doubling.tests]
[100, 200, 400, 3200, 9198]
>>> round(doubling.power_law.b, 2)
-0.5

```

The report holds the ECFs of the first half of the accepted sample and the mean and the
standard deviation of the EFECT error of its test
([The EFECT report](efect.md#the-efect-report)).

```python
>>> report = outcome.report
>>> report.sample_size, report.ecf_evals.shape, report.ecf_tval.shape
(4279, (11, 1, 100, 2), (11, 1))
>>> round(report.error_metric_mean, 4), round(report.error_metric_stdev, 4)
(0.0562, 0.0059)
>>> report.write("efect_report.json")

```

The options of `modeler` are keywords: `threshold`, `deviations`, `schedule`, `pilot_size`,
`margin`, `initial_size`, `growth`, `max_size` and `sig_figs` for the search, `count` and
`periods` for the ECFs, and `increment`, `tolerance`, `max_evaluations` and `seed` for the
sampling of the EFECT error. When no size up to `max_size` is accepted, `outcome.accepted`
is false and the report is the one of the largest sample.

## Curator

A curator simulates a sample of twice the reported size with their own implementation and
tests whether it reproduces the report. Here the curator uses the same model with another
seed:

```python
>>> report = efect.EfectReport.read("efect_report.json")
>>> curator = efect.Simulator(
...     "examples/immigration_death/model.xml",
...     times=report.simulation_times,
...     variables=report.variable_names,
...     seed=1,
... )
>>> result = efect.compare(report, curator.sample(2 * report.sample_size))
>>> result.reproduced, round(result.error, 4), result.p_value
(True, 0.0499, 1.0)

```

A model with an immigration rate of 10.5 in place of 10 does not reproduce the report.
`result.variable` and `result.time` name the cell with the largest distance of the ECFs:

```python
>>> changed = efect.Simulator(
...     "examples/immigration_death/model.xml",
...     times=report.simulation_times,
...     seed=1,
...     values={"k1": 10.5},
... )
>>> result = efect.compare(report, changed.sample(2 * report.sample_size))
>>> result.reproduced, round(result.error, 4), round(result.p_value, 4)
(False, 0.3043, 0.0033)
>>> result.variable, result.time
('X', 25.0)

```

`result.reproducibility` is the test for reproducibility of the curator's own sample, and
`result.variable_errors` holds the largest distance of the ECFs of every variable.

## The tests `ks` and `joint`

`test="ks"` and `test="joint"` run the two other tests ([The three tests](methods.md)).
Their sample size follows from the tolerance `ks_tolerance` (0.05), the level `alpha` (0.05)
and the number of distribution functions, so `modeler` simulates one sample of that size:

```python
>>> efect.sample_size(11), efect.sample_size(11, tolerance=0.1), efect.sample_size(1734)
(2436, 610, 4460)
>>> outcome = efect.modeler(simulator, test="ks")
>>> outcome
DistributionOutcome(accepted=True, size=2436)
>>> report = outcome.report
>>> report
KsReport(variables=['X'], times=11, sample_size=2436, tolerance=0.05)
>>> report.write("ks_report.json")

```

The report holds the empirical distribution function of every cell as an `Edf`: its values,
their counts, and whether it is exact or compressed to `knots` (200) values.
`outcome.accepted` is the [check on the halves](ks.md#the-check-on-the-halves) of the
sample, and `report.halves` holds its numbers.

```python
>>> edf = report.distribution(10, 0)
>>> edf
Edf(size=2436, knots=65, exact=True)
>>> edf.values[:3].tolist(), edf.counts[:3].tolist()
([64.0, 71.0, 72.0], [1, 1, 5])
>>> round(report.halves["statistic"], 4), report.halves["p_value"]
(0.0468, 1.0)

```

For these two tests a curator simulates the reported sample size. `compare` takes the
report of any test, and `efect.read_report` reads a report whatever its test is.

```python
>>> report = efect.read_report("ks_report.json")
>>> result = efect.compare(report, curator.sample(report.sample_size))
>>> result.reproduced, round(result.statistic, 4), result.p_value, result.within_tolerance
(True, 0.0312, 1.0, True)
>>> result = efect.compare(report, changed.sample(report.sample_size))
>>> result.reproduced, round(result.statistic, 4), result.exceeds_tolerance, result.rejected
(False, 0.2155, True, 10)
>>> result.p_value < 1e-40, result.variable, result.time
(True, 'X', 30.0)

```

`statistic` is the largest difference of two distribution functions, and `p_value` is the
smallest p-value of the cells, adjusted for their number. `rejected` counts the cells which
differ. `result.statistics`, `result.p_values` and `result.adjusted` are arrays of the shape
`(times, variables)`. `within_tolerance` and `exceeds_tolerance` compare the largest
difference with the tolerance of the report
([two statements](ks.md#two-statements-the-decision-and-the-tolerance)).

The test `joint` ([Whole trajectories](joint.md)) first simulates `calibration` (1000)
replicates, which scale the variables and belong to no sample. It then compares the
projections of whole replicates on `directions` (64) random directions:

```python
>>> outcome = efect.modeler(simulator, test="joint")
>>> report = outcome.report
>>> report
JointReport(variables=['X'], times=11, sample_size=3146, directions=64, tolerance=0.05)
>>> report.calibration_size, report.dimension
(1000, 10)
>>> result = efect.compare(report, curator.sample(report.sample_size))
>>> result.reproduced, round(result.p_value, 4), round(result.energy, 5)
(True, 0.3331, 0.00325)

```

`dimension` is the number of projected cells: 10, since the first of the 11 times has the
same value in every replicate. `energy` is the joint energy distance of the two samples.

The next example shuffles the replicates of the curator at every time independently. This
keeps the distribution of every cell and destroys the dependence between the times, so the
test `ks` accepts the sample and the test `joint` rejects it:

```python
>>> own = curator.replicates(0, report.sample_size)
>>> rng = np.random.default_rng(0)
>>> shuffled = np.stack(
...     [own[rng.permutation(len(own)), t] for t in range(own.shape[1])], axis=1
... )
>>> shuffled = efect.Sample.from_array(shuffled, ["X"], report.simulation_times)
>>> efect.compare(efect.read_report("ks_report.json"), shuffled).reproduced
True
>>> result = efect.compare(report, shuffled)
>>> result.reproduced, result.p_value < 1e-10, round(result.energy, 5)
(False, True, 0.04032)

```

The statistics are also functions: `ks_statistic`, `ks_p_value` (exact for two samples of
one size, asymptotic for two sizes), `energy_distance` (the square of the value of
`scipy.stats.energy_distance`, [Virtanen et al. 2020](references.md#virtanen2020)) and `holm`
([Holm 1979](references.md#holm1979)). `compare_samples` tests two samples without a
report.

```python
>>> a = np.random.default_rng(1).normal(size=300)
>>> b = np.random.default_rng(2).normal(0.3, 1.0, size=300)
>>> d = efect.ks_statistic(a, b)
>>> round(d, 4), round(efect.ks_p_value(d, 300), 7), round(efect.energy_distance(a, b), 5)
(0.1967, 1.73e-05, 0.08061)
>>> efect.holm([0.01, 0.04, 0.03]).tolist()
[0.03, 0.06, 0.06]

```

## Results of another simulator

The source of `modeler` can be any callable `(start, stop)` which returns the replicates
`start` up to `stop` as an array of the shape `(stop - start, times, variables)`. `modeler`
then also needs the names of the variables and the times. The replicate of an index must
have the same values in every call. `efect.ExternalSimulator` does this seeding for a
function which generates replicates, and `efect.modeler` takes it as it takes a
`Simulator` ([External simulators](external.md)).
Here the simulator is a Wiener process in numpy:

```python
>>> times = np.linspace(0.0, 2.0, 5)
>>> def replicates(start, stop):
...     values = np.empty((stop - start, len(times), 1))
...     for i in range(start, stop):
...         rng = np.random.default_rng([2026, i])
...         steps = rng.normal(scale=np.sqrt(np.diff(times, prepend=0.0)))
...         values[i - start, :, 0] = np.cumsum(steps)
...     return values
>>> outcome = efect.modeler(replicates, variables=["W"], times=times, threshold=0.1)
>>> outcome.accepted, [test.size for test in outcome.tests]
(True, [1000, 4508])

```

For results which exist already, call the steps yourself. `test_reproducibility` samples
the EFECT error of random halves of a sample, `EfectReport.from_sample` builds the report of
the sample it is given (here the first half), and `efect_error` is the EFECT error of two samples:

```python
>>> values = replicates(0, 2000)
>>> sample = efect.Sample.from_array(values, ["W"], times)
>>> errors = efect.test_reproducibility(sample)
>>> errors.converged, len(errors), round(errors.mean + 3 * errors.stdev, 4)
(True, 500, 0.141)
>>> report = efect.EfectReport.from_sample(
...     sample.subsample(0, 1000),
...     error_metric_mean=errors.mean,
...     error_metric_stdev=errors.stdev,
... )
>>> other = efect.Sample.from_array(replicates(2000, 4000), ["W"], times)
>>> efect.compare(report, other).reproduced
True
>>> round(efect.efect_error(sample.subsample(0, 1000), sample.subsample(1000, 2000)), 4)
0.0943

```

The functions of [libSSR](references.md#libssr) are available under these names: `ecf` (the evaluations as an array
of the shape `(count, 2)`, the real and the imaginary part), `final_value` (`eval_final`),
`ecf_compare` and `p_value` (`pvals`).

## Events, net rates and system size

The method `gillespie` executes the events of a model. The example `dosing` gives a second
dose of 100 molecules into its depot at the time 12:

```python
>>> dosing = efect.Simulator("examples/dosing/model.xml", times=[0, 11.999, 12])
>>> depot = dosing.replicates(0, 200)[:, :, 0]
>>> float(depot[:, 0].max()), bool(depot[:, 1].max() < 20), bool(depot[:, 2].min() >= 100)
(100.0, True, True)

```

By default a kinetic law which becomes negative fails the replicate. The test model
`net_rate.xml` writes a reversible reaction as one reaction `A -> B` with the net rate
`k1 * A - k2 * B` and starts from 50 `B` and no `A`:

```python
>>> net_rate = "crates/sim/tests/models/net_rate.xml"
>>> efect.Simulator(net_rate, times=[0, 100, 200]).replicates(0, 1)  # doctest: +ELLIPSIS
Traceback (most recent call last):
    ...
RuntimeError: the replicate 0 failed: ...the propensity of the reaction J is -5: ...

```

`negative_propensity="reverse"` fires such a reaction in its reverse direction, with the
absolute value of the law as its propensity:

```python
>>> reverse = efect.Simulator(
...     net_rate, times=[0, 100, 200], negative_propensity="reverse"
... )
>>> reverse.replicates(0, 1)[0].tolist()
[[0.0, 50.0], [25.0, 25.0], [25.0, 25.0]]

```

This simulates the process of the net rate, whose noise is smaller than the noise of the
two directions where both are active. At the equilibrium nothing fires, so every replicate
ends at 25 and 25 ([Net rates](cli.md#net-rates)).

In a model of rate equations the amounts are on the scale of concentrations, while a firing
changes an amount by one whole particle. The test model `rate_equation.xml` has a production
of the rate 1 and a loss of the rate `0.1 * X` and starts from `X = 0.5`, so a loss which
fires at 0.5 fails its replicate:

```python
>>> rate_equation = "crates/sim/tests/models/rate_equation.xml"
>>> efect.Simulator(rate_equation, times=[0, 50, 100]).replicates(0, 100)  # doctest: +ELLIPSIS
Traceback (most recent call last):
    ...
RuntimeError: the replicate 15 failed: ...the reaction loss takes the amount of X from 0.5 to -0.5: ...

```

`system_size` is the number of particles which one unit of the amounts of the model stands
for ([System size](cli.md#system-size)). The values stay in the units of the model:

```python
>>> scaled = efect.Simulator(rate_equation, times=[0, 50, 100], system_size=10)
>>> scaled.replicates(0, 1)[0].tolist()
[[0.5], [11.4], [10.1]]
>>> end = scaled.replicates(0, 4000)[:, 2, 0]
>>> round(float(end.mean()), 1), round(float(end.var()), 1)
(10.0, 1.0)

```

The particles at the end have a Poisson distribution of the mean 100, so the amount has the
mean 10 of the rate equation and the variance 10 over the system size.

A report holds neither `negative_propensity` nor `system_size`, so a curator uses the
settings of the modeler. The method `deterministic` ignores both.

## Threads and errors

The simulations and the tests for reproducibility release the global interpreter lock. The
package uses every CPU. `efect.set_threads(n)` sets the number of threads of the analysis
and of every `Simulator` created afterwards, `efect.get_threads()` returns it, and
`Simulator(threads=n)` sets the threads of one simulator. No result depends on the number
of threads. `Simulator.throughput` is a
dict of what the simulator has simulated and how fast.

Data which do not fit raise a `ValueError`, a file which cannot be read or written raises an
`OSError`, and a replicate which a `Simulator` cannot simulate raises a `RuntimeError`. An
exception of a callable source or of `progress` is passed on unchanged.

The package is typed (`py.typed`, `efect/_core.pyi`). In a pytest module, call
`efect.test_reproducibility` through the package: imported by its name, pytest would collect
it as a test.
