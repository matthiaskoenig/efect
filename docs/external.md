# External simulators

efect tests the results of any stochastic model, also one it cannot simulate itself: a
stochastic differential equation, an agent-based model, the output of another tool. You
write a function in Python which returns replicates, and `efect.ExternalSimulator` runs the
workflow of a modeler and of a curator on it, with each of the [three tests](methods.md)
and both schedules. A simulator in another language writes its replicates to a file, and
the [command line](#files-and-the-command-line) tests the file.

The examples run from the root of the repository, in their order. The test suite runs them
(`python/tests/test_docs.py`), so the output is the one printed here.

## A generator

A generator is a function `(rng, size)`. It returns `size` replicates as an array of the
shape `(size, times, variables)` and draws every random number from `rng`, a
`numpy.random.Generator`. Here it is a Wiener process at five times:

```python
>>> import numpy as np
>>> import efect
>>> times = np.linspace(0.0, 2.0, 5)
>>> def wiener(rng, size):
...     scale = np.sqrt(np.diff(times, prepend=0.0))
...     steps = rng.normal(scale=scale, size=(size, len(times)))
...     return np.cumsum(steps, axis=1)[:, :, None]
>>> simulator = efect.ExternalSimulator(wiener, variables=["W"], times=times)
>>> simulator
ExternalSimulator(times=5, variables=['W'])
>>> simulator.replicates(0, 3).shape
(3, 5, 1)

```

`simulator.modeler` is [`efect.modeler`](python.md#modeler) on these replicates and takes
its options: the test, the schedule, the threshold, `progress`.

```python
>>> outcome = simulator.modeler(threshold=0.1)
>>> outcome.accepted, [test.size for test in outcome.tests]
(True, [1000, 4494])
>>> doubling = simulator.modeler(threshold=0.1, schedule="doubling")
>>> [test.size for test in doubling.tests]
[100, 200, 400, 3200, 4624]
>>> simulator.modeler(test="ks")
DistributionOutcome(accepted=True, size=2120)
>>> simulator.modeler(test="joint").report
JointReport(variables=['W'], times=5, sample_size=3146, directions=64, tolerance=0.05)

```

A curator simulates with another seed and tests the sample against the report.
`simulator.sample(size)` gives the sample of the first replicates, which `efect.compare`
and `efect.compare_samples` take:

```python
>>> report = outcome.report
>>> curator = efect.ExternalSimulator(wiener, variables=["W"], times=times, seed=1)
>>> result = efect.compare(report, curator.sample(2 * report.sample_size))
>>> result.reproduced, result.p_value
(True, 1.0)
>>> result = efect.compare_samples(simulator.sample(2000), curator.sample(2000))
>>> round(result["statistic"], 4), round(result["p_value"], 4)
(0.0295, 1.0)

```

## Seeds and blocks

The schedules ask for replicates in steps: 1000 first, then the ones up to the predicted
size. A source must give the replicate of an index the same values in every call, or the
sample of a report could not be simulated again. `ExternalSimulator` takes care of this.

- It generates the replicates in blocks of `block` (1000) replicates. The block `k` holds
  the replicates `k * block` up to `(k + 1) * block`.
- For a block it calls the generator once, with the size `block` and with a generator of
  random numbers of its own: `numpy.random.default_rng(numpy.random.SeedSequence(seed,
  spawn_key=(k,)))`, the child `k` of the seed.
- A request for replicates returns the rows of the blocks it covers.

So the replicates do not depend on the requests. Any split gives the same values, bit for
bit:

```python
>>> whole = simulator.replicates(0, 2500)
>>> parts = [simulator.replicates(0, 7), simulator.replicates(7, 2500)]
>>> np.array_equal(np.concatenate(parts), whole)
True

```

The replicates depend on the seed, on `block` and on the order in which the generator
draws from `rng`. Blocks and seeds are independent streams of random numbers. A generator
which uses another source of randomness, such as `numpy.random.normal` or the clock, breaks
this. A tool which takes a seed gets one from `rng`, for example
`int(rng.integers(2**63))`.

A generator which simulates one replicate per call uses `block=1`. It is then called with
the size 1, and every replicate has its own stream:

```python
>>> def one(rng, size):
...     return wiener(rng, 1)
>>> single = efect.ExternalSimulator(one, variables=["W"], times=times, block=1)
>>> single.replicates(40, 42).shape
(2, 5, 1)

```

The values of a block are checked before they enter a sample: the shape, real numbers, and
no value which is not finite. The error names the place:

```python
>>> def broken(rng, size):
...     values = wiener(rng, size)
...     values[17, 3, 0] = np.nan
...     return values
>>> efect.ExternalSimulator(broken, variables=["W"], times=times).modeler()
Traceback (most recent call last):
    ...
ValueError: the generator returned the value nan of the variable W at the time 1.5 in the replicate 17
>>> short = efect.ExternalSimulator(
...     lambda rng, size: wiener(rng, 10), variables=["W"], times=times
... )
>>> short.replicates(0, 10)
Traceback (most recent call last):
    ...
ValueError: the generator returned the shape (10, 5, 1), expected (1000, 5, 1): 1000 replicates, 5 times and 1 variables

```

An exception of the generator itself is passed on unchanged. `simulator.throughput` is a
dict of the replicates generated so far, their values and the time spent in the generator.
An `ExternalSimulator` has no `method`, `threads` or `values`: these belong to the
generator.

## An engine with its own streams

Some engines keep a stream of random numbers per replicate and need no generator of numpy.
For such an engine the callable has the form `(first, size, seed)`. It returns the
replicates `first` up to `first + size` of the seed, again as an array of the shape
`(size, times, variables)`. `ExternalSimulator.indexed` builds the simulator. Here numpy
stands in for the engine, with one stream per replicate index:

```python
>>> def engine(first, size, seed):
...     values = np.empty((size, len(times), 1))
...     for index in range(size):
...         rng = np.random.default_rng([seed, first + index])
...         steps = rng.normal(scale=np.sqrt(np.diff(times, prepend=0.0)))
...         values[index, :, 0] = np.cumsum(steps)
...     return values
>>> indexed = efect.ExternalSimulator.indexed(engine, variables=["W"], times=times)
>>> outcome = indexed.modeler(threshold=0.1)
>>> outcome.accepted, [test.size for test in outcome.tests]
(True, [1000, 4256])
>>> np.array_equal(indexed.replicates(40, 42), engine(40, 2, 0))
True

```

The simulator calls the engine once per block with the index of its first replicate, the
size `block` and its seed. Here the contract is the one of the engine: the replicate of an
index and a seed has the same values in every call. Then the replicates do not depend on
the requests and not on `block`. The values are checked in the same way, and `modeler`,
`sample` and `replicates` are the same.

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

## A stochastic differential equation

The example `examples/external` is an epidemic model with quarantine
([Din et al. 2020](https://doi.org/10.1016/j.chaos.2020.110036)), one of the stochastic
differential equations in the code of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)
(`Din2020` in `code/sde_models.py` of <https://github.com/tjsego/ssr_project_2024>). The
susceptible \(S\), the infected \(I\) and the quarantined \(Q\) each have a noise in
proportion to their value, and \(N\) is their sum:

\[
\begin{aligned}
dS &= (\lambda - \beta S I / N - \mu_0 S)\,dt + \sigma_S S\,dW_1 \\
dI &= (\beta S I / N - (\gamma + \mu_1 + \mu_0) I + \sigma Q)\,dt + \sigma_I I\,dW_2 \\
dQ &= (\gamma I - (\mu_0 + \mu + \sigma) Q)\,dt + \sigma_Q Q\,dW_3
\end{aligned}
\]

`examples/external/din2020.py` holds the generator. It is a minimal illustration written
in numpy, without a package for stochastic differential equations. It uses the method of
Euler and Maruyama with the step 0.01 up to the time 10, for all replicates of a block at
once. The parameters, the
initial values \(S = 0.9\), \(I = 0.7\), \(Q = 0.5\) and the step are the ones of the case
"extinction" of the notebook `notebooks/pandemic_din2020.ipynb` of that repository. A
replicate holds the four variables at 21 times from 0 to 10.

![The first 1000 replicates of the stochastic differential equation over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, I, Q and N](images/external/din2020-trajectories.svg){ .figure }
![The EFECT error of the stochastic differential equation over the sample size, of efect and of the publication: the means differ by less than 1 %](images/external/din2020-error.svg){ .figure }

```python
>>> import sys
>>> sys.path.insert(0, "examples/external")
>>> from din2020 import TIMES, VARIABLES, generate
>>> sde = efect.ExternalSimulator(generate, variables=VARIABLES, times=TIMES)
>>> outcome = sde.modeler()
>>> outcome
ModelerOutcome(accepted=True, size=9950, tests=2)
>>> report = outcome.report
>>> report.sample_size, round(report.error_metric_mean, 4)
(4975, 0.0584)

```

A curator with the seed 1 reproduces the report. A model with the transmission rate
\(\beta\) of 0.6 in place of 0.5 does not:

```python
>>> from functools import partial
>>> own = efect.ExternalSimulator(generate, variables=VARIABLES, times=TIMES, seed=1)
>>> changed = efect.ExternalSimulator(
...     partial(generate, beta=0.6), variables=VARIABLES, times=TIMES, seed=1
... )
>>> result = efect.compare(report, own.sample(2 * report.sample_size))
>>> result.reproduced, result.p_value
(True, 1.0)
>>> result = efect.compare(report, changed.sample(2 * report.sample_size))
>>> result.reproduced, round(result.p_value, 4), result.variable, result.time
(False, 0.002, 'I', 10.0)

```

The tests `ks` and `joint` run on the same simulators:

```python
>>> for test in ("ks", "joint"):
...     report = sde.modeler(test=test).report
...     size = report.sample_size
...     same = efect.compare(report, own.sample(size))
...     other = efect.compare(report, changed.sample(size))
...     print(test, size, same.reproduced, other.reproduced, other.p_value < 1e-20)
ks 3248 True False True
joint 3146 True False True

```

| test | replicates of the modeler | curator, same model | curator, \(\beta = 0.6\) |
|---|---:|---|---|
| `efect` | 9950 | reproduced, p-value 1 | not reproduced, p-value 0.002 |
| `ks` | 3248 | reproduced, p-value 1 | not reproduced, p-value 4.2e-38 |
| `joint` | 1000 for the calibration and 3146 | reproduced, p-value 1 | not reproduced, p-value 5.4e-22 |

The directory holds the three reports and `results.json` with these numbers;
`python examples/external/run.py` writes them again.

The notebook of the publication prints the EFECT error of this case by sample size, tested
on the values of every step. `results.json` holds the same test with efect, which the
second figure shows:

| sample size of a half | publication | efect |
|---:|---|---|
| 10 | 1.4771 ± 0.0587 | 1.4795 ± 0.0585 |
| 50 | 0.7021 ± 0.0381 | 0.6992 ± 0.0331 |
| 100 | 0.4984 ± 0.0272 | 0.4986 ± 0.0259 |
| 500 | 0.2253 ± 0.0119 | 0.2242 ± 0.0112 |
| 1000 | 0.1582 ± 0.0084 | 0.1588 ± 0.0080 |
| 5000 | 0.0710 ± 0.0040 | 0.0710 ± 0.0038 |
| 10000 | 0.0504 ± 0.0025 | 0.0503 ± 0.0026 |

The numbers are the mean and the standard deviation of the EFECT error of a sample of twice
the size. The two implementations draw different random numbers, so their digits differ.
The means differ by less than 1 %.

## Files and the command line

The [command line](cli.md) tests the replicates of any simulator from a file of comma
separated values. The file has the header `replicate,time,<variables>` and one row per
replicate and time, the rows of a replicate together and in the order of the times.
`Sample.to_csv` writes it:

```python
>>> sde.sample(9950).to_csv("sample.csv")
>>> own.sample(9950).to_csv("curator.csv")
>>> print("\n".join(sde.sample(1).to_csv().splitlines()[:3]))
replicate,time,S,I,Q,N
0,0,0.9,0.7,0.5,2.1
0,0.5,0.9783378320532579,0.7761118040452647,0.495813510912411,2.250263147010934

```

`efect test` is the modeler of a file. It tests the replicates of the file and writes the
report with `-r`. It cannot simulate more replicates: when the sample is not reproducible,
write a larger file. `efect curator --sample` tests a file against a report of any test.

```console
$ efect test sample.csv -r efect_report.json
sample size 9950: EFECT error 0.058381 +- 0.004077 (400 evaluations)
reproducible: the statistic 0.070611 is below the threshold 0.075
$ efect curator efect_report.json --sample curator.csv
reported:  sample size 4975, EFECT error 0.058381 +- 0.004077
curator:   sample size 9950, EFECT error 0.058823 +- 0.004550 (200 evaluations)
compared:  EFECT error 0.059340 (largest for I at the time 7.5)
p-value:   1.000000 at the significance level 0.05
reproduced
```

This report is the file `examples/external/efect_report.json`, byte for byte. With
`--test ks` and `--test joint` the command states the number of replicates which the
tolerance needs and reports the whole file. For the test `joint` the first 1000 replicates
of the file are the calibration replicates:

```console
$ efect test sample.csv --test ks -r ks_report.json
sample size 9950: the tolerance 0.05 at the level 0.05 needs 3248 replicates
halves:    largest difference 0.029749 of two halves of 4975 replicates (Q at the time 0.5), p-value 1.000000
the halves agree
$ efect curator ks_report.json --sample curator.csv
reported:  test ks, sample size 9950, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.024724 (N at the time 4)
tolerance: the largest difference is at most 0.029648, within the tolerance 0.05
p-value:   0.383521 at the significance level 0.05 (0 of 84 cells rejected, Holm)
reproduced
$ efect test sample.csv --test joint -r joint_report.json
sample size 8950: the tolerance 0.05 at the level 0.05 needs 3146 replicates
halves:    largest difference 0.031955 of two halves of 4475 replicates (the direction 27), p-value 1.000000, energy distance 0.004676
the halves agree
$ efect curator joint_report.json --sample curator.csv
reported:  test joint, sample size 8950, 64 directions in 83 dimensions, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.024693 (the direction 11)
energy:    energy distance 0.005070 (between 0.000000 and 0.035989)
tolerance: the largest difference is at most 0.029609, within the tolerance 0.05
p-value:   0.554432 at the significance level 0.05 (0 of 65 hypotheses rejected, Holm)
reproduced
```

`efect compare sample.csv curator.csv` compares two files without a report
([compare](cli.md#compare)). The [JavaScript package](javascript.md) reads the same files
with `efect.sampleFromCsv` and the same reports.
