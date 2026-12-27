# Command line

With the command `efect` a modeler simulates an SBML model
([Hucka et al. 2003](references.md#hucka2003); [Keating et al. 2020](references.md#keating2020)) and writes a report, and a curator tests whether a model reproduces a report. The same tests run on the
samples of any other simulator, read from files.

## Install

The command line is a single binary with no dependencies. The
[releases](https://github.com/matthiaskoenig/efect/releases/latest) hold one archive per
platform, named `efect-<version>-<platform>`, and the file `SHA256SUMS` with their
checksums:

| platform | archive |
|---|---|
| Linux, x86_64 and aarch64 (glibc 2.28 or newer) | `linux-x86_64.tar.gz`, `linux-aarch64.tar.gz` |
| macOS, Apple silicon and Intel | `macos-arm64.tar.gz`, `macos-x86_64.tar.gz` |
| Windows, x86_64 | `windows-x86_64.zip` |

Download the archive of your platform and `SHA256SUMS`, check the archive, unpack it and
put the binary `efect` on your path:

```bash
sha256sum --check --ignore-missing SHA256SUMS
tar xzf efect-*-linux-x86_64.tar.gz
./efect-*-linux-x86_64/efect --help
```

On macOS the check is `shasum -a 256 --check --ignore-missing SHA256SUMS`. The archive
also holds the license and the notices of the code the binary links.

## Commands

| command | does |
|---|---|
| [`efect modeler`](#modeler) | simulates a model until its results are reproducible and writes the report |
| [`efect curator`](#curator) | tests whether a model or a sample reproduces a report |
| [`efect simulate`](#simulate) | simulates a sample and writes it as comma separated values |
| [`efect test`](#test) | tests a sample for reproducibility |
| [`efect compare`](#compare) | compares two samples |
| [`efect validate`](#validate) | checks a report |

`--test` chooses one of the [three tests](methods.md) for `modeler`, `test` and `compare`:
`efect` (the default), `ks` or `joint`. The sections up to `validate` show the test `efect`,
and [The tests of distribution functions](#the-tests-of-distribution-functions) shows the
other two. `curator` and `validate` need no choice, because a report names its test.

The exit code is 0 for yes, 1 for a test which answers no (not reproducible, not reproduced)
and 2 for an error. `efect <command> --help` lists every option with its default. The
commands below run in the root of the repository; their seconds and rates are the ones of a
desktop with 20 threads.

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

The verdict and the path of the report go to the standard output, the table and the last
three lines to the standard error. `values` are the numbers of the sample (replicates by
times by variables) and `firings` the firings of reactions in all replicates.

The setup of the simulation:

| option | meaning |
|---|---|
| `--method gillespie` (default) | the stochastic simulation algorithm of Gillespie, the direct method ([Gillespie 1976](references.md#gillespie1976); [Gillespie 1977](references.md#gillespie1977)) |
| `--method deterministic` | differential equations, for a model whose initial assignments draw from distributions |
| `-v`, `--variable ID` | a variable, repeatable: the id of a species for its amount, `[id]` for its concentration. By default every species which changes |
| `--end END --steps STEPS` | `STEPS` equal intervals from 0 to `END` (default 10 steps) |
| `--times T1,T2,...` | the simulation times, instead of `--end` and `--steps` |
| `--seed SEED` | the seed of the replicates (default 0) |
| `--set ID=VALUE` | a value set before the initialization of the model, repeatable |
| `--negative-propensity error` (default), `reverse` | what a negative kinetic law does with the method `gillespie`, see [Net rates](#net-rates) |
| `--system-size N` | the particles which one unit of the amounts of the model stands for, with the method `gillespie`, see [System size](#system-size). Without it the amounts are the particles |
| `--threads N` | the number of threads of the simulations and of the analysis, every CPU by default. It is an option of every command, and no result depends on it |

The test and the output:

| option | meaning |
|---|---|
| `--threshold` (0.075), `--deviations` (3) | the [convergence point](efect.md#the-convergence-point): the mean plus the deviations is below the threshold |
| `--schedule pilot` (default), `doubling` | how the sample sizes are chosen, see [The search for the sample size](efect.md#the-search-for-the-sample-size) |
| `--max-size` (100000) | the largest sample size |
| `-r`, `--report FILE` | the report (default `efect_report.json`) |
| `--history FILE` | the sizes tested, as JSON |
| `--sample FILE` | the accepted sample, as comma separated values |
| `--json` | the result as one JSON object on the standard output, with the tested sizes and the rates of the simulation |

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

A model which the method does not simulate is an error with the reason:

```console
$ efect modeler examples/bistable/model.xml --end 10 --method gillespie
error: unsupported: the method gillespie does not simulate model bistable with the kinetic law of _J1, which depends on the time
```

The method `gillespie` executes the events of a model (the example
[`dosing`](examples.md#dosing)). A trigger may compare the time with a value (`time >= 12`).
The method refuses every other trigger which reads the time, rate rules, algebraic rules,
delays and kinetic laws which depend on the time.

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
  of the curator's own test. The report is reproduced when the p-value is not below the level.

The variables and the times are the ones of the report. The seed of the curator is 1 by
default and the one of the modeler 0, because the same seed would repeat the replicates of
the report.

A model which differs from the reported one does not reproduce the report. Here the
production rate is 11 instead of 10, and the exit code is 1:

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

`efect curator efect_report.json --sample sample.csv` tests the sample of another simulator
instead of a model. The file has the shape which [`efect simulate`](#simulate) writes, with
the variables and the times of the report and at least twice its sample size of replicates.

A report does not hold the setup of its simulations. The curator gives the `--method`, the
`--negative-propensity` and the `--system-size` of the modeler, and `--set` and `--threads`
as needed. `--alpha` (0.05) is the significance level.

## simulate

```console
$ efect simulate examples/immigration_death/model.xml --end 50 --steps 50 --seed 7 -n 10176 -s sample.csv
10176 replicates: sample.csv
$ head -3 sample.csv
replicate,time,X
0,0,0
0,1,11
```

The sample has the header `replicate,time,<variables>` and one row per replicate and time,
the rows of a replicate together and in the order of the times. The setup options are the
ones of the modeler. `-n` is the number of replicates (default 1000) and `-s` the file
(default `sample.csv`).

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
two directions vanishes. Where both directions are active, their firings which cancel are
left out, so the noise is smaller than the one of the two reactions. At the equilibrium of
the rate equation nothing fires at all: every replicate above ends at 25 and 25, where the
two reactions would fluctuate around it. The setting makes a model of net rates run. For the
statistics of the noise, split the reaction into its two directions, as in the examples
`seir` and `chain`.

A firing in reverse which takes an amount below zero ends the run as a forward one does. The
method `deterministic` ignores the setting. `efect modeler`, `efect curator` and
`efect simulate` take it, and a curator uses the one of the modeler.

## System size

A model of rate equations has amounts on the scale of concentrations, and a firing of the
method `gillespie` changes an amount by the stoichiometry of its reaction, one whole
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
steps of 0.1.

- The initial amounts must be whole numbers of particles. Nothing is rounded: an amount
  which is a part of a particle (0.5 with the system size 3) ends the run at the firing which
  takes it below zero, with the amount in the units of the model and in particles. Choose a
  system size for which `N * x` is a whole number for every initial amount.
- The system size sets the noise. The mean of an amount follows the rate equation as `N`
  grows, and its standard deviation falls as `1 / sqrt(N)`. The firings of a run, and its
  time, grow in proportion to `N`. A model of rate equations does not state its system size,
  so it is a choice of the modeler, and a report is the report of the model with this system
  size.
- The simulation is the exact one of the process defined in the table. For kinetic laws of
  mass action of the order 0 and 1, and of the second order in two different species, this
  is the process of the particles. A law of a higher order in one species (`k * x^2`) has
  the power of the rate equation in place of the falling factorial of the particles, a
  difference of the order `1 / N`. A law which is no mass action defines its propensity by
  the rule of the table and by nothing else.
- Parameters, the sizes of compartments and boundary and constant species are not scaled:
  they are read in the units of the model, and no rate constant is converted.

The method `deterministic` ignores the setting. It combines with `--negative-propensity
reverse`. `efect modeler`, `efect curator` and `efect simulate` take it, and a curator uses
the one of the modeler. The examples
[`banerjee2008`, `liu2012` and `lo2005`](examples.md#the-cases-of-biomodels) are models of
BioModels which run with it, and the documentation of [sbmlsim-core](references.md#sbmlsimcore) has the details
([System size](https://matthiaskoenig.github.io/sbmlsim-core/stochastic/#system-size)).

## test

The test for reproducibility of a sample of any simulator:

```console
$ efect test sample.csv
sample size 10176: EFECT error 0.058201 +- 0.004756 (200 evaluations)
reproducible: the statistic 0.072468 is below the threshold 0.075
```

`-r FILE` writes the report of the first half of the sample. A modeler with another
simulator writes a report this way, from a file of the shape which
[`efect simulate`](#simulate) writes. `--threshold` and `--deviations` are the ones of the
modeler. The exit code is 1 for a sample which is not reproducible.

## compare

The [EFECT error](efect.md#the-efect-error) of two samples of the same variables and times.
The standard deviations of the first one, the reference, give the grids of the ECFs.

```console
$ efect simulate examples/immigration_death/model.xml --end 50 --steps 50 --seed 8 -n 10176 -s other.csv
10176 replicates: other.csv
$ efect compare sample.csv other.csv
0.04179448584933343
```

With `--test ks` or `--test joint` the command compares the distribution functions of the
two samples and prints a p-value. The samples may have different sizes. The p-values are
exact for equal sizes and asymptotic otherwise.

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
both samples together. The exit code is 0 in every case: `compare` reports and does not
decide.

## Samples of another simulator

Three commands work on files of replicates, whatever simulated them. The file has the
header `replicate,time,<variables>` and one row per replicate and time.

| step | command |
|---|---|
| a modeler tests a sample and writes its report | `efect test sample.csv --test <test> -r report.json` |
| a curator tests a sample against a report | `efect curator report.json --sample sample.csv` |
| two samples are compared without a report | `efect compare sample.csv other.csv --test <test>` |

`efect test` cannot simulate more replicates, so a sample which is not reproducible needs a
larger file. [External simulators](external.md#files-and-the-command-line) runs the three
tests on the files of a stochastic differential equation simulated in Python.

## validate

```console
$ efect validate efect_report.json
valid: 1 variables at 51 times, sample size 5088
$ efect validate ks_report.json
valid: test ks, 1 variables at 51 times, sample size 3050, tolerance 0.05
```

A report of any test which is not complete or not consistent is refused with the reason and
the exit code 2. `efect` reads the EFECT reports of [libSSR](references.md#libssr), and libSSR reads the ones of
`efect`.

## The tests of distribution functions

The tests `ks` and `joint` compare empirical distribution functions. Their methods are on the
pages [Distribution functions](ks.md) and [Whole trajectories](joint.md). The modeler of
these tests does not search for a sample size: the size follows from the tolerance, the
level and the number of distribution functions, and the command states it before the
simulation.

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
  [sample size](ks.md#the-sample-size-follows-from-a-tolerance) at which two samples of
  the model differ by at most the tolerance in every distribution function, with the stated
  probability.
- `halves` is the [check on the halves](ks.md#the-check-on-the-halves): the largest
  difference between the first and the second half of the sample, and its p-value over all
  functions. Below the level the command warns that the replicates may not be independent.
  It writes the report either way.

A curator simulates the sample size of the report (for a report of the test `efect`, twice
that size):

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
  of Holm ([Holm 1979](references.md#holm1979)). The report is reproduced when no cell is rejected. The decision and the tolerance
  are [two statements](ks.md#two-statements-the-decision-and-the-tolerance).

The test `joint` simulates calibration replicates first, which scale the variables and are
in no sample. Its lines name a direction in place of a variable and a time, and state the
energy distance of the two samples, with the interval which the compressed functions of the
report allow:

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
| `--directions` (64), `--calibration` (1000) | the directions and the calibration replicates of the test `joint` |
| `-r`, `--report FILE` | the report (default `ks_report.json` or `joint_report.json`) |

`--tolerance` is a different option: the tolerance of the sampling of the EFECT error.

`efect test sample.csv --test ks` checks the halves of the sample of another simulator, and
`-r FILE` writes the report of the whole sample. The exit code is 1 when the halves differ.

```console
$ efect test sample.csv --test ks
sample size 10176: the tolerance 0.05 at the level 0.05 needs 3050 replicates
halves:    largest difference 0.026140 of two halves of 5088 replicates (X at the time 17), p-value 1.000000
the halves agree
```

For the test `joint` the first `--calibration` replicates of the file are the calibration
replicates and the others the sample. A sample with fewer replicates than the tolerance
needs is an error: a report claims its tolerance, so report a smaller sample with a larger
`--ks-tolerance`. `efect curator report.json --sample sample.csv` tests a sample against a
report of any test. It takes the first replicates of the file: as many as the sample size of
the report for the tests `ks` and `joint`, and twice as many for the test `efect`.
