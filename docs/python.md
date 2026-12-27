# The Python package

`efect` is the EFECT analysis as a Python package: the analysis and the simulator are the
Rust crates of this repository, compiled into the extension module `efect._core`. Samples,
ECFs and reports are numpy arrays of doubles, and numpy is the only dependency.

The command line is not part of the package: it is the binary `efect` of `crates/cli`.

## Install

```bash
pip install efect
```

The package is on [PyPI](https://pypi.org/project/efect/) with one wheel per platform for
Python 3.12 or newer. A developer builds it from the repository with
[maturin](https://www.maturin.rs), which needs the Rust toolchain and a C compiler
(see [Install](install.md)):

```bash
uv venv --python 3.12 .venv && source .venv/bin/activate
uv pip install maturin numpy
maturin develop --release
```

The tests run with `uv pip install pytest` and `pytest`. The ones against the reference
implementation [libSSR](https://github.com/tjsego/libSSR) run where `libssr` is installed
and are skipped elsewhere.

The examples below run from the root of the repository, in their order. They are a test of
the package (`python/tests/test_docs.py`), so their output is the one printed here.

## The data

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

`Sample.from_array(values, variables, times)` builds a sample in one call,
`Sample.from_csv(path)` and `sample.to_csv(path)` read and write the text of the command
line (`replicate,time,<variables>`), and `sample.subsample(start, stop)` gives a part.

## The workflow of a modeler

A modeler grows a sample until it is reproducible and publishes its EFECT report with the
model. A `Simulator` simulates the replicates of an SBML model with sbmlsim-core, by the
stochastic simulation algorithm of Gillespie (`method="gillespie"`, the default) or by the
deterministic integration of a model whose initial assignments draw from distributions
(`method="deterministic"`). The replicate of an index has the same values in every call.

```python
>>> simulator = efect.Simulator(
...     "examples/immigration_death/model.xml", times=np.linspace(0, 50, 11)
... )
>>> simulator
Simulator(times=11, variables=['X'])
>>> simulator.replicates(0, 3).shape
(3, 11, 1)

```

`modeler` tests the sample for reproducibility at increasing sizes. A size is accepted at
the EFECT convergence point: the mean of the EFECT error plus three standard deviations is
below 0.075. The first size is a pilot of 1000 replicates, whose test predicts the size to
test next ([the schedule `pilot`](efect.md#the-schedule-pilot)). `progress` receives the test
of every size.

```python
>>> def progress(test):
...     print(test.size, round(test.statistic, 4), test.accepted)
>>> outcome = efect.modeler(simulator, progress=progress)
1000 0.2131 False
8558 0.0738 True
>>> outcome
ModelerOutcome(accepted=True, size=8558, tests=2)

```

`schedule="doubling"` is the schedule of the first release: the sizes 100, 200 and 400, then
the ones a fitted power law predicts.

```python
>>> doubling = efect.modeler(simulator, schedule="doubling")
>>> [test.size for test in doubling.tests]
[100, 200, 400, 3200, 9198]
>>> round(doubling.power_law.b, 2)
-0.5

```

The report holds the ECFs of the first half of the accepted sample and the mean and the
standard deviation of the EFECT error of its test. Its JSON is the one of libSSR.

```python
>>> report = outcome.report
>>> report.sample_size, report.ecf_evals.shape, report.ecf_tval.shape
(4279, (11, 1, 100, 2), (11, 1))
>>> round(report.error_metric_mean, 4), round(report.error_metric_stdev, 4)
(0.0562, 0.0059)
>>> report.write("efect_report.json")

```

The options are keywords: `threshold`, `deviations`, `schedule`, `pilot_size`, `margin`,
`initial_size`, `max_size` and `sig_figs` of the workflow, `count` and `periods` of the ECFs, and `increment`, `tolerance`,
`max_evaluations` and `seed` of the sampling of the EFECT error. When no size up to
`max_size` is accepted, `outcome.accepted` is false and the report is the one of the largest
sample.

## The workflow of a curator

A curator simulates a sample of twice the reported size with an implementation of their
own, here the same model with another seed, and tests whether it reproduces the report:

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

A model with another rate of the immigration (10.5 for 10) does not reproduce it:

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

`result.reproducibility` is the curator's own test for reproducibility, and
`result.variable_errors` the largest distance of the ECFs of every variable.

## The tests of distribution functions

`test="ks"` and `test="joint"` run the two other [tests](methods.md). Their sample size
follows from the tolerance `ks_tolerance` (0.05), the level `alpha` (0.05) and the number of
distribution functions, so nothing is searched:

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

The report holds the empirical distribution function of every variable at every time, an
`Edf`: its values, their counts, and whether it is exact or compressed to `knots` (200)
values. `outcome.accepted` is the [check on the halves](methods.md#the-check-on-the-halves)
of the sample, whose numbers are `report.halves`.

```python
>>> edf = report.distribution(10, 0)
>>> edf
Edf(size=2436, knots=65, exact=True)
>>> edf.values[:3].tolist(), edf.counts[:3].tolist()
([64.0, 71.0, 72.0], [1, 1, 5])
>>> round(report.halves["statistic"], 4), report.halves["p_value"]
(0.0468, 1.0)

```

A curator simulates the reported sample size, not twice that size, and `compare` tests the
report of any test. `efect.read_report` reads a report whatever its test is.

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

`statistic` is the largest difference of two distribution functions and `p_value` the
smallest p-value of the cells, adjusted for their number; `rejected` counts the cells which
differ, and `result.statistics`, `result.p_values` and `result.adjusted` are arrays of the
shape `(times, variables)`. `within_tolerance` and `exceeds_tolerance` compare the largest
difference with the tolerance of the report
([two statements](methods.md#two-statements-the-decision-and-the-tolerance)).

The test `joint` simulates `calibration` (1000) replicates first, which scale the variables
and are in no sample, and compares the projections of whole replicates on `directions` (64)
random directions:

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

`dimension` is the number of cells which are projected: the 11 times without the first,
whose value is the same in every replicate. `energy` is the joint energy distance of the two
samples. The joint test sees what the test of every cell cannot: here the times of the
curator's replicates are shuffled against each other, which keeps the distribution of every
cell and destroys the dependence between the times.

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

The statistics are functions of their own: `ks_statistic`, `ks_p_value` (exact for two
samples of one size, asymptotic for two sizes), `energy_distance` (the square of the value
of `scipy.stats.energy_distance`), `holm`, and `compare_samples` for two samples without a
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

## The results of another simulator

The analysis works on numbers, whatever produced them. The source of `modeler` is any
callable `(start, stop)` which returns the replicates `start` up to `stop` as an array of
the shape `(stop - start, times, variables)`, together with the names of the variables and
the times. A replicate of an index has the same values in every call. Here the simulator is
a Wiener process in numpy:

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

Results which exist already are analysed step by step. `test_reproducibility` samples the
EFECT error of random halves of a sample, `EfectReport.from_sample` writes the report of
its first half, and `efect_error` is the EFECT error of two samples:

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

The functions below the workflows are the ones of libSSR: `ecf` (the evaluations as an array
of the shape `(count, 2)`, the real and the imaginary part), `final_value` (`eval_final`),
`ecf_compare` and `p_value` (`pvals`).

```python
>>> cell = values[:, 4, 0]
>>> evaluations = efect.ecf(cell, efect.final_value(cell), count=100)
>>> evaluations.shape, evaluations[0].tolist()
((100, 2), [1.0, 0.0])
>>> efect.ecf_compare(evaluations, evaluations)
0.0
>>> efect.p_value(0.1, 0.01, 0.2, 100)
0.019801980198019802

```

## Events and net rates

The events of a model execute in a simulation of Gillespie as in a deterministic one. The
example `dosing` gives a second dose of 100 molecules into its depot at the time 12:

```python
>>> dosing = efect.Simulator("examples/dosing/model.xml", times=[0, 11.999, 12])
>>> depot = dosing.replicates(0, 200)[:, :, 0]
>>> float(depot[:, 0].max()), bool(depot[:, 1].max() < 20), bool(depot[:, 2].min() >= 100)
(100.0, True, True)

```

A kinetic law which becomes negative is no propensity: by default it fails the replicate.
The model `net_rate.xml` of the tests writes a reversible reaction as one reaction `A -> B`
with the net rate `k1 * A - k2 * B`, and starts from 50 `B` and no `A`:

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

This simulates the process of the net rate. It is the process of the reversible reaction
only where the law is forward minus backward mass action and one of the two directions
vanishes; where both are active the firings which cancel are left out, so the noise is
smaller, and at the equilibrium nothing fires: every replicate ends at 25 and 25
([Net rates](cli.md#net-rates)). A curator uses the setting of the modeler, since a report
does not hold it. The deterministic method ignores the setting.

A model of rate equations has amounts on the scale of concentrations, where a firing changes
an amount by one whole particle. The model `rate_equation.xml` of the tests has a production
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
for: a value `x` is `system_size * x` particles, the propensity of a reaction is
`system_size` times its kinetic law, and a firing changes `x` by the stoichiometry over
`system_size`. The values stay in the units of the model:

```python
>>> scaled = efect.Simulator(rate_equation, times=[0, 50, 100], system_size=10)
>>> scaled.replicates(0, 1)[0].tolist()
[[0.5], [11.4], [10.1]]
>>> end = scaled.replicates(0, 4000)[:, 2, 0]
>>> round(float(end.mean()), 1), round(float(end.var()), 1)
(10.0, 1.0)

```

The particles at the end have a Poisson distribution of the mean 100, so the amount has the
mean 10 of the rate equation and the variance 10 over the system size. The initial amounts
must be whole numbers of particles; the simulation is the exact one of the particles for
kinetic laws of the order 0 and 1 and differs from it by terms of the order
`1 / system_size` for a law of a higher order in one species
([System size](cli.md#system-size)). A model does not state its system size, which sets the
noise: it is part of the setup, and a curator uses the one of the modeler. The deterministic
method ignores the setting.

## Threads and errors

The simulations and the tests for reproducibility release the global interpreter lock, so
other threads of Python go on while they run. A `Simulator` uses every CPU, or `threads`.
`Simulator.throughput` is a dict of what it simulated so far and how fast: the replicates,
their values and, with the method of Gillespie, the firings of the reactions, the seconds
of the compilation and of the simulations, and the replicates and firings per second.

Data which do not fit raise a `ValueError`, a file which cannot be read or written an
`OSError`, and a replicate which a `Simulator` cannot simulate a `RuntimeError`. An
exception of a callable source or of `progress` is passed on as it is.

The module is typed (`py.typed`, `efect/_core.pyi`). In a test module of pytest call
`efect.test_reproducibility` through the package: imported by its name it would be
collected as a test.
