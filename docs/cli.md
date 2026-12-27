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
| [`efect compare`](#compare) | the EFECT error of two samples |
| [`efect validate`](#validate) | checks a report |

The exit code is 0 for yes, 1 for a test which answers no (not reproducible, not reproduced)
and 2 for an error. The outputs below are the ones of the commands, run in the root of the
repository; the seconds and the rates are the ones of a desktop with 20 threads.

## modeler

```console
$ efect modeler examples/immigration_death/model.xml --end 50 --steps 50
examples/immigration_death/model.xml: 1 variables at 51 times
     size        mean       stdev   statistic   evals
      100    0.577421    0.052923    0.736192     500
      200    0.408787    0.035481    0.515229     400
      400    0.291209    0.026235    0.369914     800
     3200    0.102945    0.008526    0.128522     200
    10320    0.056901    0.004742    0.071127     200  accepted
reproducible: EFECT sample size 10320, EFECT error 0.056901 +- 0.004742 (0.1 s)
report: efect_report.json
simulated: 10,320 replicates, 375,346 per second on 20 threads, 526,320 values
firings:   9,290,599, 337,906,378 per second
time:      compile 0.00 s, simulation 0.03 s, analysis 0.12 s
```

Every row is the [test for reproducibility](efect.md#the-test-for-reproducibility) of one
sample size: the mean and the standard deviation of the EFECT error of random halves, the
statistic (mean plus three standard deviations) and the number of evaluations. The first size
whose statistic is below the threshold 0.075 is accepted; the sizes on the way to it follow
from [a fit of the statistic](efect.md#the-search-for-the-sample-size). The report holds the
first half of the accepted sample.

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
| `--threshold` (0.075), `--deviations` (3) | the convergence point: mean plus the deviations below the threshold |
| `--initial-size` (100), `--max-size` (100000) | the first and the largest sample size |
| `--tolerance` (0.001) | the relative change of the mean EFECT error at which its sampling ends |
| `--sampling-seed` (0) | the seed of the halves |
| `--ecf-count` (100), `--ecf-periods` (5) | the evaluations and the periods of every ECF |
| `--sig-figs` (6) | the significant figures the results are rounded to |

The output:

| option | meaning |
|---|---|
| `-r`, `--report FILE` | the report (default `efect_report.json`) |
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
      100    0.577421    0.052923    0.736192     500
      200    0.408787    0.035481    0.515229     400
      400    0.291209    0.026235    0.369914     800
     1000    0.183521    0.016280    0.232361     500
simulated: 1,000 replicates, 269,580 per second on 20 threads, 51,000 values
firings:   900,471, 242,749,365 per second
time:      compile 0.00 s, simulation 0.00 s, analysis 0.06 s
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
  "efect_sample_size": 10320,
  "error_mean": 0.056900509800143266,
  "error_stdev": 0.004742053311965493,
  "power_law": {
    "a": 7.489106526689155,
    "b": -0.5036811522921951
  },
  "report": "efect_report.json",
  "seconds": 0.145691453,
  "statistic": 0.07112666973603975,
  "tests": [
    { "accepted": false, "evaluations": 500, "mean": 0.577421, "size": 100, "statistic": 0.736192, "stdev": 0.052923 },
    "..."
  ],
  "threshold": 0.075,
  "throughput": {
    "analysis_seconds": 0.11543589800000001,
    "compile_seconds": 0.00169879,
    "firings": 9290599,
    "firings_per_second": 331464432.1101324,
    "replicates": 10320,
    "replicates_per_second": 368190.78504804336,
    "simulation_seconds": 0.028028947000000002,
    "threads": 20,
    "values": 526320
  }
}
```

(The numbers of the tests are shortened here.)

## curator

A curator tests a report against replicates of a model:

```console
$ efect curator efect_report.json examples/immigration_death/model.xml
reported:  sample size 5160, EFECT error 0.056901 +- 0.004742
curator:   sample size 10320, EFECT error 0.056785 +- 0.004777 (400 evaluations)
compared:  EFECT error 0.056574 (largest for X at the time 32)
p-value:   1.000000 at the significance level 0.05
reproduced
simulated: 10,320 replicates, 308,385 per second on 20 threads, 526,320 values
firings:   9,295,400, 277,767,460 per second
time:      compile 0.00 s, simulation 0.03 s, analysis 0.12 s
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
reported:  sample size 5160, EFECT error 0.056901 +- 0.004742
curator:   sample size 10320, EFECT error 0.057249 +- 0.004763 (300 evaluations)
compared:  EFECT error 0.583954 (largest for X at the time 47)
p-value:   0.003322 at the significance level 0.05
not reproduced
simulated: 10,320 replicates, 364,074 per second on 20 threads, 526,320 values
firings:   10,224,992, 360,722,360 per second
time:      compile 0.00 s, simulation 0.03 s, analysis 0.09 s
```

The exit code is 1. The curator's own sample is as reproducible as the one of the modeler
(0.057), but it is ten times further from the report than its halves are from each other.

`--sample FILE` tests the sample of another simulator instead of a model: comma separated
values with the header `replicate,time,<variables>`, the variables and the times of the report
and twice its sample size of replicates at least.

```console
$ efect curator efect_report.json --sample sample.csv
reported:  sample size 5160, EFECT error 0.056901 +- 0.004742
curator:   sample size 10320, EFECT error 0.057168 +- 0.005144 (300 evaluations)
compared:  EFECT error 0.054137 (largest for X at the time 35)
p-value:   1.000000 at the significance level 0.05
reproduced
```

Options: `--method`, `--seed`, `--set`, `--negative-propensity`, `--system-size`, `--threads`
as for the modeler, `--alpha` (the significance level, 0.05), `--ecf-periods`, `--tolerance`,
`--sampling-seed` and `--json`. A report does not hold the setup of its simulations: a curator
gives the method, the negative propensity and the system size of the modeler.

## simulate

```console
$ efect simulate examples/immigration_death/model.xml --end 50 --steps 50 --seed 7 -n 10320 -s sample.csv
10320 replicates: sample.csv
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
sample size 10320: EFECT error 0.057168 +- 0.005144 (300 evaluations)
reproducible: the statistic 0.072600 is below the threshold 0.075
```

`-r FILE` writes the report of the first half of the sample: this is how a modeler with
another simulator writes a report, from a file of the shape above. The options
of the test are the ones of the modeler; the exit code is 1 for a sample which is not
reproducible.

## compare

The [EFECT error](efect.md#the-efect-error) of two samples of the same variables and times.
The standard deviations of the first one, the reference, give the grids of the ECFs.

```console
$ efect simulate examples/immigration_death/model.xml --end 50 --steps 50 --seed 8 -n 10320 -s other.csv
10320 replicates: other.csv
$ efect compare sample.csv other.csv
0.03988039118033916
```

## validate

```console
$ efect validate efect_report.json
valid: 1 variables at 51 times, sample size 5160
```

A report which is not complete or not consistent is refused with the reason and the exit
code 2. `efect` reads the reports of libSSR, and libSSR reads the ones of `efect`.
