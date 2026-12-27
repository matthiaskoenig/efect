# External simulators

efect tests the results of any stochastic model, also one it cannot simulate itself: a
stochastic differential equation, an agent-based model, the output of another tool. You
wrap the simulator in a function in Python which returns replicates, and
`efect.ExternalSimulator` stands for it wherever a [`Simulator`](python.md) of an SBML
model stands: `efect.modeler` runs the workflow of a modeler on it with each of the
[three tests](methods.md) and both schedules, and its samples go to `efect.compare`. A
simulator in another language writes its replicates to a file, and the
[command line](#files-and-the-command-line) tests the file.

## Install

`ExternalSimulator` is part of the Python package ([Python](python.md#install)). The main
example of this page simulates with the package
[sde-core](references.md#sdecore)
([repository](https://github.com/matthiaskoenig/sde)), which is no dependency of efect and
needs Python 3.13 or newer:

```bash
pip install efect sde-core
```

The examples run from the root of the repository, in their order. The test suite runs them
(`python/tests/test_docs.py`), so the output is the one printed here.

## A stochastic differential equation with sde-core

sde-core integrates stochastic differential equations which are written as SBML with an
annotation for the stochastic terms. The example
[`examples/sde`](https://github.com/matthiaskoenig/efect/tree/main/examples/sde) is an
epidemic model with quarantine ([Din et al. 2020](references.md#din2020)),
one of the stochastic differential equations of
[Sego et al. 2026](references.md#sego2026) (`Din2020` in
`code/sde_models.py` of <https://github.com/tjsego/ssr_project_2024>). The susceptible
\(S\), the infected \(I\) and the quarantined \(Q\) each have a noise in proportion to
their value, and \(N\) is their sum:

\[
\begin{aligned}
dS &= (\lambda - \beta S I / N - \mu_0 S)\,dt + \sigma_S S\,dW_1 \\
dI &= (\beta S I / N - (\gamma + \mu_1 + \mu_0) I + \sigma Q)\,dt + \sigma_I I\,dW_2 \\
dQ &= (\gamma I - (\mu_0 + \mu + \sigma) Q)\,dt + \sigma_Q Q\,dW_3
\end{aligned}
\]

`examples/sde/din2020.xml` holds the model. The parameters, the initial values \(S = 0.9\),
\(I = 0.7\), \(Q = 0.5\) and the step 0.01 of the method of Euler and Maruyama
([Maruyama 1955](references.md#maruyama1955); [Kloeden and Platen 1992](references.md#kloeden1992)) are the ones of the case "extinction" of the notebook `notebooks/pandemic_din2020.ipynb` of that
repository. A replicate holds the four variables at 21 times from 0 to 10.

![The first 1000 replicates of the stochastic differential equation over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, I, Q and N](images/external/din2020-trajectories.svg){ .figure }

sde-core gives every trajectory its own stream of random numbers: the trajectory of an
index and a seed has the same values in every call. The function for efect therefore has
the form `(first, size, seed)`. It returns the replicates `first` up to `first + size` of
the seed as an array of the shape `(size, times, variables)`, and
`ExternalSimulator.indexed` builds the simulator from it:

```python
>>> from pathlib import Path
>>> import numpy as np
>>> import sde
>>> import efect
>>> model = Path("examples/sde/din2020.xml").read_text()
>>> variables = ["S", "I", "Q", "N"]
>>> times = np.linspace(0, 10, 21)
>>> def trajectories(first, size, seed, model=model):
...     values = sde.simulate_array(
...         model, times=times, variables=variables, dt=0.01,
...         trajectories=size, first_trajectory=first, seed=seed,
...     )
...     # sde-core orders the values (trajectories, variables, times)
...     return np.asarray(values).transpose(0, 2, 1)
>>> simulator = efect.ExternalSimulator.indexed(
...     trajectories, variables=variables, times=times
... )
>>> simulator
ExternalSimulator(times=21, variables=['S', 'I', 'Q', 'N'])
>>> simulator.replicates(0, 3).shape
(3, 21, 4)

```

[`efect.modeler`](python.md#modeler) takes the simulator as it takes a `Simulator`, with
the same options: the test, the schedule, the threshold, `progress`.

```python
>>> outcome = efect.modeler(simulator)
>>> outcome
ModelerOutcome(accepted=True, size=9522, tests=2)
>>> report = outcome.report
>>> report.sample_size, round(report.error_metric_mean, 4)
(4761, 0.0598)
>>> [test.size for test in efect.modeler(simulator, schedule="doubling").tests]
[100, 200, 400, 3200, 10160]

```

A curator simulates with another seed and tests the sample against the report.
`simulator.sample(size)` gives the sample of the first replicates, which `efect.compare`
and `efect.compare_samples` take. The curator with the seed 1 reproduces the report. A
model with the transmission rate \(\beta\) of 0.6 in place of 0.5 does not:

```python
>>> from functools import partial
>>> own = efect.ExternalSimulator.indexed(
...     trajectories, variables=variables, times=times, seed=1
... )
>>> result = efect.compare(report, own.sample(2 * report.sample_size))
>>> result.reproduced, result.p_value
(True, 1.0)
>>> other = model.replace('"transmission rate" value="0.5"', '"transmission rate" value="0.6"')
>>> changed = efect.ExternalSimulator.indexed(
...     partial(trajectories, model=other), variables=variables, times=times, seed=1
... )
>>> result = efect.compare(report, changed.sample(2 * report.sample_size))
>>> result.reproduced, round(result.p_value, 4), result.variable, result.time
(False, 0.0025, 'I', 10.0)

```

The tests `ks` and `joint` run on the same simulators:

```python
>>> for test in ("ks", "joint"):
...     report = efect.modeler(simulator, test=test).report
...     size = report.sample_size
...     same = efect.compare(report, own.sample(size))
...     different = efect.compare(report, changed.sample(size))
...     print(test, size, same.reproduced, different.reproduced, different.p_value < 1e-20)
ks 3248 True False True
joint 3146 True False True

```

| test | replicates of the modeler | curator, same model | curator, \(\beta = 0.6\) |
|---|---:|---|---|
| `efect` | 9522 | reproduced, p-value 1 | not reproduced, p-value 0.0025 |
| `ks` | 3248 | reproduced, p-value 1 | not reproduced, p-value 1.0e-48 |
| `joint` | 1000 for the calibration and 3146 | reproduced, p-value 1 | not reproduced, p-value 4.5e-31 |

The directory of the example holds the three reports and `results.json` with these
numbers; `python examples/sde/run.py` writes them again. sde-core does not promise the
same digits on another platform or in another version. A report written elsewhere can
therefore have other digits, and a curator reproduces it all the same.

The notebook of the publication prints the EFECT error of this case by sample size, tested
on the values of every step. `results.json` holds the same test with efect on the
trajectories of sde-core:

![The EFECT error of the stochastic differential equation over the sample size, of efect with sde-core and of the publication](images/external/din2020-error.svg){ .figure }

| sample size of a half | publication | efect with sde-core |
|---:|---|---|
| 10 | 1.4771 ± 0.0587 | 1.4821 ± 0.0613 |
| 50 | 0.7021 ± 0.0381 | 0.6973 ± 0.0314 |
| 100 | 0.4984 ± 0.0272 | 0.5003 ± 0.0242 |
| 500 | 0.2253 ± 0.0119 | 0.2236 ± 0.0121 |
| 1000 | 0.1582 ± 0.0084 | 0.1588 ± 0.0076 |
| 5000 | 0.0710 ± 0.0040 | 0.0705 ± 0.0037 |
| 10000 | 0.0504 ± 0.0025 | 0.0498 ± 0.0024 |

The numbers are the mean and the standard deviation of the EFECT error of a sample of twice
the size. The implementations draw different random numbers, so their digits differ. The
means differ by less than 1.2 %.

## A generator in numpy

A simulator without streams of its own takes its random numbers from efect. The function
then has the form `(rng, size)`: it returns `size` replicates as an array of the shape
`(size, times, variables)` and draws every random number from `rng`, a
`numpy.random.Generator` ([Harris et al. 2020](references.md#harris2020)). Here it is a Wiener process at five times:

```python
>>> grid = np.linspace(0.0, 2.0, 5)
>>> def wiener(rng, size):
...     scale = np.sqrt(np.diff(grid, prepend=0.0))
...     steps = rng.normal(scale=scale, size=(size, len(grid)))
...     return np.cumsum(steps, axis=1)[:, :, None]
>>> walk = efect.ExternalSimulator(wiener, variables=["W"], times=grid)
>>> outcome = efect.modeler(walk, threshold=0.1)
>>> outcome.accepted, [test.size for test in outcome.tests]
(True, [1000, 4494])
>>> efect.modeler(walk, test="ks")
DistributionOutcome(accepted=True, size=2120)

```

[`examples/external/din2020.py`](https://github.com/matthiaskoenig/efect/tree/main/examples/external)
is the epidemic model above in this form, with the method of Euler and Maruyama written in
numpy. Its replicates have the distribution of the ones of sde-core: a curator with this
generator reproduces the report of the example (`python/tests/test_sde.py`).

## Seeds and blocks

The schedules ask for replicates in steps: 1000 first, then the ones up to the predicted
size. A source must give the replicate of an index the same values in every call, or the
sample of a report could not be simulated again. `ExternalSimulator` takes care of this.
It generates the replicates in blocks of `block` (1000) replicates, where the block `k`
holds the replicates `k * block` up to `(k + 1) * block`, and a request returns the rows
of the blocks it covers.

- With `ExternalSimulator.indexed` the function is called once per block with the index of
  the first replicate, the size `block` and the seed of the simulator. The contract is the
  one of the engine: the replicate of an index and a seed has the same values in every
  call. sde-core guarantees this through `first_trajectory`, for any number of threads.
  The replicates then depend on the seed alone, not on `block`.
- With a function `(rng, size)` the block `k` gets a generator of random numbers of its
  own: `numpy.random.default_rng(numpy.random.SeedSequence(seed, spawn_key=(k,)))`, the
  child `k` of the seed. The replicates depend on the seed, on `block` and on the order in
  which the function draws from `rng`. A function which uses another source of randomness,
  such as `numpy.random.normal` or the clock, breaks this.

So the replicates do not depend on the requests. Any split gives the same values, bit for
bit, and the replicates of sde-core are its own trajectories whatever the block:

```python
>>> whole = simulator.replicates(0, 2500)
>>> parts = [simulator.replicates(0, 7), simulator.replicates(7, 2500)]
>>> np.array_equal(np.concatenate(parts), whole)
True
>>> small = efect.ExternalSimulator.indexed(
...     trajectories, variables=variables, times=times, block=64
... )
>>> np.array_equal(small.replicates(0, 2500), trajectories(0, 2500, 0))
True
>>> parts = [walk.replicates(0, 7), walk.replicates(7, 2500)]
>>> np.array_equal(np.concatenate(parts), walk.replicates(0, 2500))
True

```

A function which simulates one replicate per call uses `block=1`. The values of a block
are checked before they enter a sample: the shape, real numbers, and no value which is not
finite. The error names the place:

```python
>>> def broken(rng, size):
...     values = wiener(rng, size)
...     values[17, 3, 0] = np.nan
...     return values
>>> efect.modeler(efect.ExternalSimulator(broken, variables=["W"], times=grid))
Traceback (most recent call last):
    ...
ValueError: the generator returned the value nan of the variable W at the time 1.5 in the replicate 17

```

An exception of the function itself is passed on unchanged. `simulator.throughput` is a
dict of the replicates generated so far, their values and the time spent in the function:

```python
>>> sorted(simulator.throughput)
['replicates', 'replicates_per_second', 'simulation_seconds', 'values']

```

An `ExternalSimulator` has the options `variables`, `times`, `seed` and `block`. The
method, the values of the model and the threads belong to the function, so an option of a
`Simulator` such as `method`, `values`, `threads`, `negative_propensity` or `system_size`
is refused when the simulator is created:

```python
>>> efect.ExternalSimulator(wiener, variables=["W"], times=grid, system_size=100)
Traceback (most recent call last):
    ...
TypeError: an ExternalSimulator has no option `system_size`: it is an option of a Simulator of an SBML model. The generator sets the method, the values of the model and the threads of an external simulator

```

## What a curator needs

A curator needs the report and the model: the equations, the parameters and the initial
values. The variables, the times and the sample size are in the report. The seed and the
block of the modeler are not needed. A curator should not use them, since the same
generator with the same seed repeats the replicates of the modeler and tests nothing.

- With the generator of the modeler, a curator uses another seed, as above.
- With an own implementation, a curator simulates the variables at the times of the
  report (`report.variable_names`, `report.simulation_times`) and passes the sample to
  `efect.compare`. This also tests the implementation.

The sample of a curator has twice the reported size for a report of the test `efect` and
the reported size for the tests `ks` and `joint`.

## Files and the command line

The [command line](cli.md) tests the replicates of any simulator from a file of comma
separated values. The file has the header `replicate,time,<variables>` and one row per
replicate and time, the rows of a replicate together and in the order of the times.
`Sample.to_csv` writes it:

```python
>>> simulator.sample(9522).to_csv("sample.csv")
>>> own.sample(9522).to_csv("curator.csv")
>>> print("\n".join(simulator.sample(1).to_csv().splitlines()[:3]))
replicate,time,S,I,Q,N
0,0,0.9,0.7,0.5,2.1
0,0.5,0.8865639993756903,0.6515723502132513,0.3670699031042674,1.9052062526932092

```

`efect test` is the modeler of a file. It tests the replicates of the file and writes the
report with `-r`. It cannot simulate more replicates: when the sample is not reproducible,
write a larger file. `efect curator --sample` tests a file against a report of any test.

```console
$ efect test sample.csv -r efect_report.json
sample size 9522: EFECT error 0.059832 +- 0.004279 (500 evaluations)
reproducible: the statistic 0.072670 is below the threshold 0.075
$ efect curator efect_report.json --sample curator.csv
reported:  sample size 4761, EFECT error 0.059832 +- 0.004279
curator:   sample size 9522, EFECT error 0.060186 +- 0.004368 (400 evaluations)
compared:  EFECT error 0.061250 (largest for S at the time 0.5)
p-value:   1.000000 at the significance level 0.05
reproduced
```

This report is the file `examples/sde/efect_report.json`, byte for byte. With
`--test ks` and `--test joint` the command states the number of replicates which the
tolerance needs and reports the whole file. For the test `joint` the first 1000 replicates
of the file are the calibration replicates:

```console
$ efect test sample.csv --test ks -r ks_report.json
sample size 9522: the tolerance 0.05 at the level 0.05 needs 3248 replicates
halves:    largest difference 0.023524 of two halves of 4761 replicates (I at the time 6.5), p-value 1.000000
the halves agree
$ efect curator ks_report.json --sample curator.csv
reported:  test ks, sample size 9522, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.019429 (S at the time 4)
tolerance: the largest difference is at most 0.024365, within the tolerance 0.05
p-value:   1.000000 at the significance level 0.05 (0 of 84 cells rejected, Holm)
reproduced
$ efect test sample.csv --test joint -r joint_report.json
sample size 8522: the tolerance 0.05 at the level 0.05 needs 3146 replicates
halves:    largest difference 0.035438 of two halves of 4261 replicates (the direction 29), p-value 0.616283, energy distance 0.004785
the halves agree
$ efect curator joint_report.json --sample curator.csv
reported:  test joint, sample size 8522, 64 directions in 83 dimensions, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.021474 (the direction 50)
energy:    energy distance 0.003867 (between 0.000000 and 0.030066)
tolerance: the largest difference is at most 0.026402, within the tolerance 0.05
p-value:   1.000000 at the significance level 0.05 (0 of 65 hypotheses rejected, Holm)
reproduced
```

`efect compare sample.csv curator.csv` compares two files without a report
([compare](cli.md#compare)). The [JavaScript package](javascript.md) reads the same files
with `efect.sampleFromCsv` and the same reports.
