# Command line

`efect` is the binary of `crates/cli` ([Install](install.md)). It simulates the replicates of
an SBML model with sbmlsim-core and analyses them, or analyses the samples of any simulator
from files.

| command | does |
|---|---|
| [`efect modeler`](#modeler) | simulates a model until its results are reproducible and writes the EFECT report |
| [`efect curator`](#curator) | tests whether a model or a sample reproduces a report |
| [`efect simulate`](#simulate) | simulates a sample and writes it as comma separated values |
| [`efect test`](#test) | tests a sample for reproducibility |
| [`efect compare`](#compare) | compares two samples |
| [`efect validate`](#validate) | checks a report |

`--test` chooses one of the [three tests](methods.md) for `modeler`, `test` and `compare`:
`efect` (the default), `ks` or `joint`. The first sections are the test `efect`;
[The tests of distribution functions](#the-tests-of-distribution-functions) has the other
two. `curator` and `validate` need no choice: a report names its test.

The exit code is 0 for yes, 1 for a test which answers no (not reproducible, not reproduced)
and 2 for an error. The outputs below are the ones of the commands, run in the root of the
repository; the seconds and the rates are the ones of a desktop with 20 threads.

## modeler

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50
examples/immigration_death/model.xml: 1 variables at 51 times
     size        mean       stdev   statistic   evals
     1000    0.183521    0.016280    0.232361     500
    10176    0.058173    0.005572    0.074890     400  accepted
reproducible: EFECT sample size 10176, EFECT error 0.058173 +- 0.005572 (0.2 s)
report: efect_report.json
simulated: 10,176 replicates, 379,517 per second on 20 threads, 518,976 values
firings:   9,161,222, 341,670,345 per second
time:      compile 0.00 s, simulation 0.03 s, analysis 0.13 s
```

Every row is the [test for reproducibility](efect.md#the-test-for-reproducibility) of one
sample size: the mean and the standard deviation of the EFECT error of random halves, the
statistic (mean plus three standard deviations) and the number of evaluations. The first size
whose statistic is below the threshold 0.075 is accepted. The first row is the pilot of 1000
replicates, whose statistic [predicts the size](efect.md#the-schedule-pilot) of the second
row. The report holds the first half of the accepted sample.

`--schedule doubling` is the schedule of the first release, which starts at 100 replicates,
doubles and then fits a power law to the tested sizes:

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50 --schedule doubling
examples/immigration_death/model.xml: 1 variables at 51 times
     size        mean       stdev   statistic   evals
      100    0.577421    0.052923    0.736192     500
      200    0.408787    0.035481    0.515229     400
      400    0.291209    0.026235    0.369914     800
     3200    0.102945    0.008526    0.128522     200
    10320    0.056901    0.004742    0.071127     200  accepted
reproducible: EFECT sample size 10320, EFECT error 0.056901 +- 0.004742 (0.2 s)
report: efect_report.json
simulated: 10,320 replicates, 419,963 per second on 20 threads, 526,320 values
firings:   9,290,599, 378,072,808 per second
time:      compile 0.00 s, simulation 0.02 s, analysis 0.12 s
```

The verdict and the path of the report go to the standard output. The table and the last
three lines go to the standard error: what was simulated at which rate, and where the time
went. `values` are the numbers of the sample (replicates by times by variables), `firings` the
firings of reactions in all replicates (with the method of Gillespie), `compile` the loading
and compilation of the model, and `analysis` the tests of all sizes and the ECFs of the report.

The setup of the simulation:

| option | meaning |
|---|---|
| `--method gillespie` (default) | the stochastic simulation algorithm of Gillespie |
| `--method deterministic` | differential equations, for a model whose initial assignments draw from distributions |
| `-v`, `--variable ID` | a variable, repeatable: the id of a species for its amount, `[id]` for its concentration. By default every species which changes |
| `--end END --steps STEPS` | `STEPS` equal intervals from 0 to `END` (default 10 steps) |
| `--times T1,T2,...` | the simulation times, instead of `--end` and `--steps` |
| `--seed SEED` | the seed of the replicates (default 0) |
| `--set ID=VALUE` | a value set before the initialization of the model, repeatable |
| `--negative-propensity error` (default), `reverse` | what a negative kinetic law does with the method of Gillespie, see [Net rates](#net-rates) |
| `--system-size N` | the particles which one unit of the amounts of the model stands for, with the method of Gillespie, see [System size](#system-size). Without it the amounts are the particles |
| `--threads N` | the number of threads, every CPU by default |

The test:

| option | meaning |
|---|---|
| `--test efect` (default), `ks`, `joint` | the test, see [The tests of distribution functions](#the-tests-of-distribution-functions) |
| `--threshold` (0.075), `--deviations` (3) | the convergence point: mean plus the deviations below the threshold |
| `--schedule pilot` (default), `doubling` | how the sample sizes are chosen |
| `--pilot-size` (1000), `--margin` (1.06) | the pilot and the margin of the size it predicts, of the schedule `pilot` |
| `--initial-size` (100) | the first sample size of the schedule `doubling` |
| `--max-size` (100000) | the largest sample size |
| `--tolerance` (0.001) | the relative change of the mean EFECT error at which its sampling ends |
| `--sampling-seed` (0) | the seed of the halves |
| `--ecf-count` (100), `--ecf-periods` (5) | the evaluations and the periods of every ECF |
| `--sig-figs` (6) | the significant figures the results are rounded to |

The output:

| option | meaning |
|---|---|
| `-r`, `--report FILE` | the report (default `efect_report.json`; `ks_report.json` and `joint_report.json` for the other tests) |
| `--history FILE` | the sizes tested, as JSON |
| `--sample FILE` | the accepted sample, as comma separated values |
| `--json` | the result as one JSON object on the standard output |

A model which does not become reproducible up to the largest size ends with the exit code 1.
The report then holds the sample of that size, whose statistics tell how far it is from
reproducible:

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50 --max-size 1000
examples/immigration_death/model.xml: 1 variables at 51 times
     size        mean       stdev   statistic   evals
     1000    0.183521    0.016280    0.232361     500
simulated: 1,000 replicates, 350,153 per second on 20 threads, 51,000 values
firings:   900,471, 315,302,779 per second
time:      compile 0.00 s, simulation 0.00 s, analysis 0.02 s
not reproducible at the largest sample size 1000: the statistic 0.232361 is not below the threshold 0.075 (the report efect_report.json holds the sample of this size)
```

A model the method does not simulate is an error with the reason of the engine:

```console
$ efect modeler examples/bistable/model.xml --end 10 --method gillespie
error: unsupported: the method gillespie does not simulate model bistable with the kinetic law of _J1, which depends on the time
```

The events of a model execute in a simulation of Gillespie as in a deterministic one
(the example [`dosing`](examples.md#dosing)). A trigger may compare the time with a value
(`time >= 12`); the engine refuses every other trigger which reads the time, as it refuses
rate rules, algebraic rules, delays and kinetic laws which depend on the time.

With `--json` the result is one object, with the throughput in numbers:

```json
{
  "accepted": true,
  "efect_sample_size": 10176,
  "error_mean": 0.0581728790731892,
  "error_stdev": 0.005572457964844545,
  "power_law": {
    "a": 7.554641268376641,
    "b": -0.5
  },
  "report": "efect_report.json",
  "seconds": 0.143596634,
  "statistic": 0.07489025296772284,
  "test": "efect",
  "tests": [
    { "accepted": false, "evaluations": 500, "mean": 0.183521, "size": 1000, "statistic": 0.232361, "stdev": 0.016280 },
    "..."
  ],
  "threshold": 0.075,
  "throughput": {
    "analysis_seconds": 0.11649610499999999,
    "compile_seconds": 0.002190935,
    "firings": 9161222,
    "firings_per_second": 380785104.0776312,
    "replicates": 10176,
    "replicates_per_second": 422964.2310920939,
    "simulation_seconds": 0.024058772000000003,
    "threads": 20,
    "values": 518976
  }
}
```

(The numbers of the tests are shortened here.)

## curator

A curator tests a report against replicates of a model:

```console
$ efect curator efect_report.json examples/immigration_death/model.xml
reported:  sample size 5088, EFECT error 0.058173 +- 0.005572
curator:   sample size 10176, EFECT error 0.057801 +- 0.005324 (600 evaluations)
compared:  EFECT error 0.053428 (largest for X at the time 34)
p-value:   1.000000 at the significance level 0.05
reproduced
simulated: 10,176 replicates, 411,755 per second on 20 threads, 518,976 values
firings:   9,164,913, 370,842,789 per second
time:      compile 0.00 s, simulation 0.02 s, analysis 0.16 s
```

- `reported` is what the report states: the size of its sample and the EFECT error of the test
  of the modeler.
- `curator` is the curator's own sample of twice that size and its own test for
  reproducibility.
- `compared` is the EFECT error between a random half of the curator's sample and the ECFs of
  the report, with the variable and the time of the largest distance.
- The [p-value](efect.md#the-test-of-a-curator) is the probability that this error is a draw
  of the curator's own test; the report is reproduced when it is not below the level.

The variables and the times are the ones of the report. The seed of the curator is 1 by
default, not the 0 of the modeler: the same seed would repeat the replicates of the report.

A model which is not the reported one does not reproduce the report. Here the production rate
is 11 instead of 10:

```console
$ efect curator efect_report.json examples/immigration_death/model.xml --set k1=11
reported:  sample size 5088, EFECT error 0.058173 +- 0.005572
curator:   sample size 10176, EFECT error 0.057358 +- 0.005021 (600 evaluations)
compared:  EFECT error 0.582352 (largest for X at the time 47)
p-value:   0.001664 at the significance level 0.05
not reproduced
simulated: 10,176 replicates, 410,490 per second on 20 threads, 518,976 values
firings:   10,081,408, 406,674,484 per second
time:      compile 0.00 s, simulation 0.02 s, analysis 0.16 s
```

The exit code is 1. The curator's own sample is as reproducible as the one of the modeler
(0.057), but it is ten times further from the report than its halves are from each other.

`--sample FILE` tests the sample of another simulator instead of a model: comma separated
values with the header `replicate,time,<variables>`, the variables and the times of the report
and twice its sample size of replicates at least.

```console
$ efect curator efect_report.json --sample sample.csv
reported:  sample size 5088, EFECT error 0.058173 +- 0.005572
curator:   sample size 10176, EFECT error 0.058201 +- 0.004756 (200 evaluations)
compared:  EFECT error 0.059287 (largest for X at the time 10)
p-value:   1.000000 at the significance level 0.05
reproduced
```

Options: `--method`, `--seed`, `--set`, `--negative-propensity`, `--system-size`, `--threads`
as for the modeler, `--alpha` (the significance level, 0.05), `--ecf-periods`, `--tolerance`,
`--sampling-seed` and `--json`. A report does not hold the setup of its simulations: a curator
gives the method, the negative propensity and the system size of the modeler.

## simulate

```console
$ efect simulate examples/immigration_death/model.xml --end 50 --steps 50 --seed 7 -n 10176 -s sample.csv
10176 replicates: sample.csv
$ head -3 sample.csv
replicate,time,X
0,0,0
0,1,11
```

The sample has one row per replicate and time, the rows of a replicate together and in the
order of the times. The setup options are the ones of the modeler; `-n` is the number of
replicates (1000 by default).

## Net rates

A model of rate equations often writes a reversible reaction as one reaction with the net
rate of its two directions as its kinetic law. The model `net_rate.xml` of the tests is one:
`A -> B` with the law `k1 * A - k2 * B`, from 50 `B` and no `A`. The law is negative, which is
no propensity, so by default the first replicate ends the run:

```console
$ efect simulate crates/sim/tests/models/net_rate.xml --end 200 --steps 2 -n 3
error: the sample source failed: the replicate 0 failed: integration failed at t = 0 (flag -1006): the propensity of the reaction J is -5: the kinetic law of a stochastic simulation is not negative (split a reversible reaction into its two directions, or fire a net rate in reverse with the setting negative_propensity)
```

`--negative-propensity reverse` fires a reaction whose law is negative in its reverse
direction, with the absolute value of the law as its propensity:

```console
$ efect simulate crates/sim/tests/models/net_rate.xml --end 200 --steps 2 -n 3 --negative-propensity reverse -s net_rate.csv
3 replicates: net_rate.csv
$ head -4 net_rate.csv
replicate,time,A,B
0,0,0,50
0,100,25,25
0,200,25,25
```

What this simulates is the process of the net rate, exactly. It is the process of the
reversible reaction only where the law is forward minus backward mass action and one of the
two directions vanishes. Where both directions are active their firings which cancel are left
out, so the noise is smaller than the one of the two reactions, and at the equilibrium of the
rate equation nothing fires at all: every replicate above ends at 25 and 25, where the two
reactions would fluctuate around it. The setting therefore runs a model of net rates at all;
for the statistics of the noise the reaction is split into its two directions, as in the
examples `seir` and `chain`. A firing in reverse which takes an amount below zero ends the run
as a forward one does, and the deterministic method ignores the setting.

The setting is part of the setup like the method: `efect modeler`, `efect curator` and
`efect simulate` take it, and a curator uses the one of the modeler.

## System size

A model of rate equations has amounts on the scale of concentrations, and a firing of the
method of Gillespie changes an amount by the stoichiometry of its reaction, one whole
particle. The model `rate_equation.xml` of the tests is one: a production of the rate 1 and
a loss of the rate `0.1 * X`, from `X = 0.5`. A loss which fires at 0.5 takes the amount
below zero, which ends the run:

```console
$ efect simulate crates/sim/tests/models/rate_equation.xml --end 100 --steps 2 -n 100
error: the sample source failed: the replicate 15 failed: integration failed at t = 1.6066989029915906 (flag -1006): the reaction loss takes the amount of X from 0.5 to -0.5: the amount is no whole number of particles, and the firing takes more of them than there are
```

`--system-size N` runs such a model as it is written, with the number `N` of particles which
one unit of its amounts stands for:

| | without | with `--system-size N` |
|---|---|---|
| a value `x` of the model | `x` particles | `N * x` particles |
| the propensity of a reaction with the kinetic law `v` | `v(x)` | `N * v(x)`, the law at the values of the model |
| one firing | changes `x` by the stoichiometry | changes `x` by the stoichiometry over `N` |
| the values of the sample and of the report | in the units of the model | in the units of the model |

```console
$ efect simulate crates/sim/tests/models/rate_equation.xml --end 100 --steps 2 -n 100 --system-size 10 -s rate_equation.csv
100 replicates: rate_equation.csv
$ head -4 rate_equation.csv
replicate,time,X
0,0,0.5
0,50,11.4
0,100,10.1
```

With 10 particles per unit the 0.5 of the start are 5 particles and the amounts move in
steps of 0.1. What to know about the setting:

- **The initial amounts must be whole numbers of particles.** Nothing is rounded: an amount
  which is a part of a particle (0.5 with the system size 3) ends the run at the firing which
  takes it below zero, with the amount in the units of the model and in particles. Choose a
  system size for which `N * x` is a whole number for every initial amount.
- **It sets the noise.** The mean of an amount follows the rate equation as `N` grows, and
  its standard deviation falls as `1 / sqrt(N)`. The firings of a run, and its time, grow in
  proportion to `N`. A model of rate equations does not state its system size, so it is a
  choice of the modeler, and a report is the report of the model with this system size.
- **What is exact.** The simulation is the exact one of the process defined above. For
  kinetic laws of mass action of the order 0 and 1, and of the second order in two different
  species, this is the process of the particles. A law of a higher order in one species
  (`k * x^2`) has the power of the rate equation in place of the falling factorial of the
  particles, a difference of the order `1 / N`. A law which is no mass action defines its
  propensity by this rule and by nothing else.
- **What is not scaled.** Parameters, the sizes of compartments and boundary and constant
  species are read in the units of the model, and no rate constant is converted.

The deterministic method ignores the setting. It combines with `--negative-propensity
reverse`, and like it is part of the setup: `efect modeler`, `efect curator` and
`efect simulate` take it, and a curator uses the one of the modeler. The examples
[`banerjee2008`, `liu2012` and `lo2005`](examples.md#the-cases-of-biomodels) are models of
BioModels which run with it, and the documentation of sbmlsim-core has the details
([System size](https://matthiaskoenig.github.io/sbmlsim-core/stochastic/#system-size)).

## test

The test for reproducibility of a sample of any simulator:

```console
$ efect test sample.csv
sample size 10176: EFECT error 0.058201 +- 0.004756 (200 evaluations)
reproducible: the statistic 0.072468 is below the threshold 0.075
```

`-r FILE` writes the report of the first half of the sample: this is how a modeler with
another simulator writes a report, from a file of the shape above. The options
of the test are the ones of the modeler; the exit code is 1 for a sample which is not
reproducible.

## compare

The [EFECT error](efect.md#the-efect-error) of two samples of the same variables and times.
The standard deviations of the first one, the reference, give the grids of the ECFs.

```console
$ efect simulate examples/immigration_death/model.xml --end 50 --steps 50 --seed 8 -n 10176 -s other.csv
10176 replicates: other.csv
$ efect compare sample.csv other.csv
0.04179448584933343
```

With `--test ks` or `--test joint` the two samples are compared by their distribution
functions, with a p-value. The samples may have different sizes; the p-values are exact for
equal sizes and asymptotic otherwise.

```console
$ efect compare sample.csv other.csv --test ks
largest difference of the distribution functions 0.018082 (X at the time 9)
p-value 1.000000 (exact, Holm over 51 cells)
$ efect compare sample.csv other.csv --test joint
largest difference of the distribution functions 0.016018 (the direction 50 of 64 in 50 dimensions)
energy distance 0.001077
p-value 1.000000 (exact, Holm over 64 directions)
```

The test `joint` scales every variable and time by the mean and the standard deviation of
both samples together (`--directions`, `--projection-seed` as for the modeler). The exit code
is 0 in every case: `compare` reports and does not decide.

## validate

```console
$ efect validate efect_report.json
valid: 1 variables at 51 times, sample size 5088
$ efect validate ks_report.json
valid: test ks, 1 variables at 51 times, sample size 3050, tolerance 0.05
```

A report of any test which is not complete or not consistent is refused with the reason and
the exit code 2. `efect` reads the EFECT reports of libSSR, and libSSR reads the ones of
`efect`.

## The tests of distribution functions

The tests [`ks` and `joint`](methods.md) compare empirical distribution functions. Their
modeler does not search for a sample size: the size follows from the tolerance, the level and
the number of distribution functions, and is stated before the simulation.

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50 --test ks
examples/immigration_death/model.xml: 1 variables at 51 times
sample size 3050: two samples differ by at most 0.05 in each of 51 distribution functions with the probability 0.95 at least (0.0 s)
halves:    largest difference 0.053770 of two halves of 1525 replicates (X at the time 29), p-value 1.000000
report: ks_report.json
simulated: 3,050 replicates, 434,594 per second on 20 threads, 155,550 values
firings:   2,743,730, 390,953,216 per second
time:      compile 0.00 s, simulation 0.01 s, analysis 0.00 s
```

- The first line is the claim of the report: the
  [sample size](methods.md#the-sample-size-follows-from-a-tolerance) at which two samples of
  the model differ by at most the tolerance in every distribution function, with the stated
  probability.
- `halves` is the [check on the halves](methods.md#the-check-on-the-halves): the largest
  difference between the first and the second half of the sample, and its p-value over all
  functions. Below the level the command warns that the replicates may not be independent;
  the report is written either way.

A curator simulates the sample size of the report, not twice that size:

```console
$ efect curator ks_report.json examples/immigration_death/model.xml
reported:  test ks, sample size 3050, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.036066 (X at the time 6)
tolerance: the largest difference is at most 0.036066, within the tolerance 0.05
p-value:   1.000000 at the significance level 0.05 (0 of 51 cells rejected, Holm)
reproduced
simulated: 3,050 replicates, 414,627 per second on 20 threads, 155,550 values
firings:   2,744,536, 373,101,229 per second
time:      compile 0.00 s, simulation 0.01 s, analysis 0.00 s
```

- `compared` is the largest difference of a distribution function of the curator's sample and
  of the report, with its variable and time.
- `tolerance` compares that difference with the tolerance of the report: *within* it, *above*
  it, or not resolved by the compressed functions of the report.
- The `p-value` is the smallest one of the cells, adjusted for their number by the procedure
  of Holm; the report is reproduced when no cell is rejected. The decision and the tolerance
  are [two statements](methods.md#two-statements-the-decision-and-the-tolerance).

A production rate of 10.2 instead of 10 moves the mean of `X` by a fifth of its standard
deviation, which the test sees in nearly every cell:

```console
$ efect curator ks_report.json examples/immigration_death/model.xml --set k1=10.2
reported:  test ks, sample size 3050, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.105902 (X at the time 23)
tolerance: the largest difference is at least 0.105902, above the tolerance 0.05
p-value:   1.3e-13 at the significance level 0.05 (47 of 51 cells rejected, Holm)
not reproduced
simulated: 3,050 replicates, 218,981 per second on 20 threads, 155,550 values
firings:   2,799,498, 200,995,624 per second
time:      compile 0.00 s, simulation 0.01 s, analysis 0.00 s
```

The test `joint` simulates calibration replicates first, which scale the variables and are
in no sample, and compares the projections of whole replicates on random directions. It also
states the joint energy distance of the two samples, with the interval which the compressed
functions of the report allow:

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50 --test joint
examples/immigration_death/model.xml: 1 variables at 51 times
sample size 3146 after 1000 calibration replicates: two samples differ by at most 0.05 in each of 65 distribution functions with the probability 0.95 at least (0.0 s)
halves:    largest difference 0.047044 of two halves of 1573 replicates (the direction 44), p-value 1.000000, energy distance 0.010381
report: joint_report.json
simulated: 4,146 replicates, 219,167 per second on 20 threads, 211,446 values
firings:   3,731,412, 197,250,981 per second
time:      compile 0.00 s, simulation 0.02 s, analysis 0.01 s
$ efect curator joint_report.json examples/immigration_death/model.xml
reported:  test joint, sample size 3146, 64 directions in 50 dimensions, tolerance 0.05 at the level 0.05
compared:  largest difference of the distribution functions 0.041004 (the direction 52)
energy:    energy distance 0.007023 (between 0.000913 and 0.018874)
tolerance: the largest difference is at most 0.046090, within the tolerance 0.05
p-value:   0.655287 at the significance level 0.05 (0 of 65 hypotheses rejected, Holm)
reproduced
simulated: 3,146 replicates, 242,711 per second on 20 threads, 160,446 values
firings:   2,831,034, 218,411,355 per second
time:      compile 0.00 s, simulation 0.01 s, analysis 0.00 s
```

| option | meaning |
|---|---|
| `--ks-tolerance` (0.05) | the tolerance: the largest difference of two distribution functions, a probability. The sample size grows with its inverse square |
| `--alpha` (0.05) | the level: the probability with which two samples of the model may differ by more than the tolerance, and the level of the check on the halves |
| `--knots` (200) | the largest number of values of a distribution function in the report; 0 stores every function exactly |
| `--directions` (64), `--projection-seed` (0) | the number and the seed of the directions of the test `joint` |
| `--calibration` (1000) | the calibration replicates of the test `joint` |
| `--sig-figs` (6) | the significant figures the results are rounded to |

`--tolerance` is the tolerance of the sampling of the EFECT error, which is why the one of
these tests has another name. `efect test sample.csv --test ks` checks the halves of the
sample of another simulator and writes the report of the whole sample with `-r FILE`; for
the test `joint` the first `--calibration` replicates of the file are the calibration
replicates and the others the sample. The exit code is 1 when the halves differ. A sample
with fewer replicates than the tolerance needs is an error: a report claims its tolerance,
so a smaller sample is reported with a larger `--ks-tolerance`. `efect curator report.json
--sample sample.csv` tests a sample against a report of any test, with the first replicates
of the sample size of the report.

```console
$ efect test sample.csv --test ks
sample size 10176: the tolerance 0.05 at the level 0.05 needs 3050 replicates
halves:    largest difference 0.026140 of two halves of 5088 replicates (X at the time 17), p-value 1.000000
the halves agree
```
