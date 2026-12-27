<!-- Written by scripts/examples_doc.py from examples/: do not edit by hand. -->

# Examples

The repository holds 14 examples in [`examples/`](https://github.com/matthiaskoenig/efect/tree/main/examples): the test cases of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) from
[tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024) (MIT license) as SBML
models which carry their own randomness, and two models of our own (`immigration_death` and
`dosing`, which shows an event in a stochastic simulation). Each
has its model `model.xml`, the EFECT report `efect_report.json` which the command line wrote,
and `tests.json`, the sample sizes tested on the way to it. The web application offers all of
them: the name of an example opens it there.

The randomness of an example is either the firings of its reactions (the method `gillespie`)
or a parameter or initial value which the model draws from a distribution (the SBML package
distrib, with the method `deterministic`).

## Overview

Every example is compared at 51 times. The EFECT sample size is the size of the accepted
sample; its report holds half of it. The EFECT error is the mean and the standard deviation of
the error of two random halves of the accepted sample.

| example | method | variables | EFECT sample size | EFECT error | sizes tested |
|---|---|---:|---:|---|---:|
| [`immigration_death`](#immigration_death) | gillespie | 1 | 10320 | 0.0569 ± 0.0047 | 5 |
| [`seir`](#seir) | gillespie | 5 | 11294 | 0.0590 ± 0.0042 | 5 |
| [`chain`](#chain) | gillespie | 4 | 15240 | 0.0493 ± 0.0050 | 6 |
| [`dosing`](#dosing) | gillespie | 2 | 11952 | 0.0536 ± 0.0054 | 5 |
| [`chain_parameter`](#chain_parameter) | deterministic | 4 | 9662 | 0.0522 ± 0.0065 | 5 |
| [`sir`](#sir) | deterministic | 4 | 10148 | 0.0528 ± 0.0060 | 5 |
| [`bistable`](#bistable) | deterministic | 2 | 10110 | 0.0538 ± 0.0059 | 5 |
| [`bistable_threshold`](#bistable_threshold) | deterministic | 2 | 10392 | 0.0545 ± 0.0050 | 5 |
| [`oscillator`](#oscillator) | deterministic | 2 | 10634 | 0.0567 ± 0.0048 | 5 |
| [`pendulum_speed`](#pendulum_speed) | deterministic | 2 | 9928 | 0.0515 ± 0.0062 | 5 |
| [`pendulum_angle`](#pendulum_angle) | deterministic | 2 | 10682 | 0.0529 ± 0.0061 | 5 |
| [`pendulum_parameter`](#pendulum_parameter) | deterministic | 2 | 10364 | 0.0539 ± 0.0060 | 5 |
| [`lorenz`](#lorenz) | deterministic | 3 | 10492 | 0.0577 ± 0.0043 | 5 |
| [`coinfection`](#coinfection) | deterministic | 5 | 9932 | 0.0521 ± 0.0064 | 5 |

## The examples

Every example has two figures. The first shows its first 1000 replicates over the time, for
every variable: the median, the band from the 5 % to the 95 % quantile and three single
replicates. The second shows the EFECT error of two random halves of the sample for every
size the modeler tested: its mean and its mean plus three standard deviations, which the
modeler compares with the threshold 0.075, and the power law it fits to choose the next size.
The size at which the point is below the threshold is the EFECT sample size.

### immigration_death

**Immigration and death.** A species with a constant production and a first order loss: its amount at every time has a Poisson distribution.

- Method `gillespie`, variables `X`, 51 times from 0 to 50, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10320. The last one is the EFECT sample size; the report holds 5160 replicates.
- EFECT error 0.056901 ± 0.004742, statistic 0.071127, from 200 evaluations.
- Source: efect.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=immigration_death).

![The first 1000 replicates of immigration_death over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of X](images/examples/immigration_death-trajectories.svg){ .figure }
![The EFECT error of immigration_death over the sample sizes 100, 200, 400, 3200, 10320, with the threshold 0.075 and the power law of exponent -0.50](images/examples/immigration_death-error.svg){ .figure }

```bash
efect modeler examples/immigration_death/model.xml --end 50 --steps 50 -v X
```

### seir

**SEIR with virus.** A susceptible, exposed, infectious and recovered population with a virus which the infectious produce.

- Method `gillespie`, variables `S`, `E`, `I`, `R`, `V`, 51 times from 0 to 100, seed 0.
- Sizes tested: 100, 200, 400, 3200, 11294. The last one is the EFECT sample size; the report holds 5647 replicates.
- EFECT error 0.059038 ± 0.004227, statistic 0.071718, from 200 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=seir).

![The first 1000 replicates of seir over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, E, I, R, V](images/examples/seir-trajectories.svg){ .figure }
![The EFECT error of seir over the sample sizes 100, 200, 400, 3200, 11294, with the threshold 0.075 and the power law of exponent -0.50](images/examples/seir-error.svg){ .figure }

```bash
efect modeler examples/seir/model.xml --end 100 --steps 50 -v S -v E -v I -v R -v V
```

### chain

**Reaction chain.** A chain of four species with a reversible step, the example model of tellurium, in particle numbers.

- Method `gillespie`, variables `S1`, `S2`, `S3`, `S4`, 51 times from 0 to 50, seed 0.
- Sizes tested: 100, 200, 400, 3200, 12192, 15240. The last one is the EFECT sample size; the report holds 7620 replicates.
- EFECT error 0.049317 ± 0.005015, statistic 0.064362, from 500 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=chain).

![The first 1000 replicates of chain over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S1, S2, S3, S4](images/examples/chain-trajectories.svg){ .figure }
![The EFECT error of chain over the sample sizes 100, 200, 400, 3200, 12192, 15240, with the threshold 0.075 and the power law of exponent -0.50](images/examples/chain-error.svg){ .figure }

```bash
efect modeler examples/chain/model.xml --end 50 --steps 50 -v S1 -v S2 -v S3 -v S4
```

### dosing

**Dosing with an event.** A drug in molecule numbers which is absorbed from a depot and eliminated: an event gives the second dose at the time 12, in a stochastic simulation.

- Method `gillespie`, variables `depot`, `central`, 51 times from 0 to 24, seed 0.
- Sizes tested: 100, 200, 400, 3200, 11952. The last one is the EFECT sample size; the report holds 5976 replicates.
- EFECT error 0.053637 ± 0.005396, statistic 0.069823, from 300 evaluations.
- Source: efect.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=dosing).

![The first 1000 replicates of dosing over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of depot, central](images/examples/dosing-trajectories.svg){ .figure }
![The EFECT error of dosing over the sample sizes 100, 200, 400, 3200, 11952, with the threshold 0.075 and the power law of exponent -0.50](images/examples/dosing-error.svg){ .figure }

```bash
efect modeler examples/dosing/model.xml --end 24 --steps 50 -v depot -v central
```

### chain_parameter

**Reaction chain with a random rate constant.** The reaction chain as differential equations, its first rate constant from a normal distribution.

- Method `deterministic`, variables `S1`, `S2`, `S3`, `S4`, 51 times from 0 to 50, seed 0.
- Sizes tested: 100, 200, 400, 3200, 9662. The last one is the EFECT sample size; the report holds 4831 replicates.
- EFECT error 0.052176 ± 0.006479, statistic 0.071613, from 300 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=chain_parameter).

![The first 1000 replicates of chain_parameter over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S1, S2, S3, S4](images/examples/chain_parameter-trajectories.svg){ .figure }
![The EFECT error of chain_parameter over the sample sizes 100, 200, 400, 3200, 9662, with the threshold 0.075 and the power law of exponent -0.50](images/examples/chain_parameter-error.svg){ .figure }

```bash
efect modeler examples/chain_parameter/model.xml --method deterministic --end 50 --steps 50 -v S1 -v S2 -v S3 -v S4
```

### sir

**SIR with virus.** A viral infection of susceptible cells, the infection rate from a normal distribution.

- Method `deterministic`, variables `S`, `I`, `R`, `V`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10148. The last one is the EFECT sample size; the report holds 5074 replicates.
- EFECT error 0.052836 ± 0.006020, statistic 0.070896, from 200 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=sir).

![The first 1000 replicates of sir over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, I, R, V](images/examples/sir-trajectories.svg){ .figure }
![The EFECT error of sir over the sample sizes 100, 200, 400, 3200, 10148, with the threshold 0.075 and the power law of exponent -0.50](images/examples/sir-error.svg){ .figure }

```bash
efect modeler examples/sir/model.xml --method deterministic --end 10 --steps 50 -v S -v I -v R -v V
```

### bistable

**Bistable system.** A system with two stable states, its initial value from a uniform distribution over both basins.

- Method `deterministic`, variables `y`, `z`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10110. The last one is the EFECT sample size; the report holds 5055 replicates.
- EFECT error 0.053829 ± 0.005911, statistic 0.071561, from 1100 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=bistable).

![The first 1000 replicates of bistable over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of y, z](images/examples/bistable-trajectories.svg){ .figure }
![The EFECT error of bistable over the sample sizes 100, 200, 400, 3200, 10110, with the threshold 0.075 and the power law of exponent -0.50](images/examples/bistable-error.svg){ .figure }

```bash
efect modeler examples/bistable/model.xml --method deterministic --end 10 --steps 50 -v y -v z
```

### bistable_threshold

**Bistable system with a random threshold.** The bistable system, its unstable state from a normal distribution.

- Method `deterministic`, variables `y`, `z`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10392. The last one is the EFECT sample size; the report holds 5196 replicates.
- EFECT error 0.054511 ± 0.004951, statistic 0.069365, from 300 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=bistable_threshold).

![The first 1000 replicates of bistable_threshold over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of y, z](images/examples/bistable_threshold-trajectories.svg){ .figure }
![The EFECT error of bistable_threshold over the sample sizes 100, 200, 400, 3200, 10392, with the threshold 0.075 and the power law of exponent -0.50](images/examples/bistable_threshold-error.svg){ .figure }

```bash
efect modeler examples/bistable_threshold/model.xml --method deterministic --end 10 --steps 50 -v y -v z
```

### oscillator

**Oscillator with a random frequency.** A harmonic oscillator, its frequency from a normal distribution.

- Method `deterministic`, variables `Y`, `Z`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10634. The last one is the EFECT sample size; the report holds 5317 replicates.
- EFECT error 0.056682 ± 0.004836, statistic 0.071189, from 700 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=oscillator).

![The first 1000 replicates of oscillator over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of Y, Z](images/examples/oscillator-trajectories.svg){ .figure }
![The EFECT error of oscillator over the sample sizes 100, 200, 400, 3200, 10634, with the threshold 0.075 and the power law of exponent -0.50](images/examples/oscillator-error.svg){ .figure }

```bash
efect modeler examples/oscillator/model.xml --method deterministic --end 10 --steps 50 -v Y -v Z
```

### pendulum_speed

**Nonlinear pendulum with a random initial speed.** A nonlinear pendulum, its initial angular speed from a normal distribution.

- Method `deterministic`, variables `t`, `v`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 9928. The last one is the EFECT sample size; the report holds 4964 replicates.
- EFECT error 0.051456 ± 0.006205, statistic 0.070071, from 400 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=pendulum_speed).

![The first 1000 replicates of pendulum_speed over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of t, v](images/examples/pendulum_speed-trajectories.svg){ .figure }
![The EFECT error of pendulum_speed over the sample sizes 100, 200, 400, 3200, 9928, with the threshold 0.075 and the power law of exponent -0.50](images/examples/pendulum_speed-error.svg){ .figure }

```bash
efect modeler examples/pendulum_speed/model.xml --method deterministic --end 10 --steps 50 -v t -v v
```

### pendulum_angle

**Nonlinear pendulum with a random initial angle.** A nonlinear pendulum, its initial angle from a normal distribution.

- Method `deterministic`, variables `t`, `v`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10682. The last one is the EFECT sample size; the report holds 5341 replicates.
- EFECT error 0.052851 ± 0.006140, statistic 0.071271, from 600 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=pendulum_angle).

![The first 1000 replicates of pendulum_angle over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of t, v](images/examples/pendulum_angle-trajectories.svg){ .figure }
![The EFECT error of pendulum_angle over the sample sizes 100, 200, 400, 3200, 10682, with the threshold 0.075 and the power law of exponent -0.50](images/examples/pendulum_angle-error.svg){ .figure }

```bash
efect modeler examples/pendulum_angle/model.xml --method deterministic --end 10 --steps 50 -v t -v v
```

### pendulum_parameter

**Nonlinear pendulum with a random parameter.** A nonlinear pendulum, its parameter from a normal distribution.

- Method `deterministic`, variables `t`, `v`, 51 times from 0 to 10, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10364. The last one is the EFECT sample size; the report holds 5182 replicates.
- EFECT error 0.053896 ± 0.005982, statistic 0.071841, from 500 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=pendulum_parameter).

![The first 1000 replicates of pendulum_parameter over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of t, v](images/examples/pendulum_parameter-trajectories.svg){ .figure }
![The EFECT error of pendulum_parameter over the sample sizes 100, 200, 400, 3200, 10364, with the threshold 0.075 and the power law of exponent -0.50](images/examples/pendulum_parameter-error.svg){ .figure }

```bash
efect modeler examples/pendulum_parameter/model.xml --method deterministic --end 10 --steps 50 -v t -v v
```

### lorenz

**Lorenz system with random initial values.** The chaotic system of Lorenz, its three initial values from normal distributions.

- Method `deterministic`, variables `x`, `y`, `z`, 51 times from 0 to 5, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10492. The last one is the EFECT sample size; the report holds 5246 replicates.
- EFECT error 0.057687 ± 0.004305, statistic 0.070602, from 500 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024 (the system of the paper, with random initial values instead of a stochastic simulation, which has no meaning for its negative rates).
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=lorenz).

![The first 1000 replicates of lorenz over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of x, y, z](images/examples/lorenz-trajectories.svg){ .figure }
![The EFECT error of lorenz over the sample sizes 100, 200, 400, 3200, 10492, with the threshold 0.075 and the power law of exponent -0.50](images/examples/lorenz-error.svg){ .figure }

```bash
efect modeler examples/lorenz/model.xml --method deterministic --end 5 --steps 50 -v x -v y -v z
```

### coinfection

**Coinfection of influenza and pneumococcus.** A viral infection with a bacterial coinfection which an event starts at day 7, the infection rate from a normal distribution.

- Method `deterministic`, variables `T`, `I1`, `I2`, `V`, `P`, 51 times from 0 to 18, seed 0.
- Sizes tested: 100, 200, 400, 3200, 9932. The last one is the EFECT sample size; the report holds 4966 replicates.
- EFECT error 0.052124 ± 0.006439, statistic 0.071443, from 300 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=coinfection).

![The first 1000 replicates of coinfection over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of T, I1, I2, V, P](images/examples/coinfection-trajectories.svg){ .figure }
![The EFECT error of coinfection over the sample sizes 100, 200, 400, 3200, 9932, with the threshold 0.075 and the power law of exponent -0.50](images/examples/coinfection-error.svg){ .figure }

```bash
efect modeler examples/coinfection/model.xml --method deterministic --end 18 --steps 50 -v T -v I1 -v I2 -v V -v P
```

## Reproduce the reports

```bash
cargo build --release -p efect-cli
examples/reports.sh target/release/efect
```

writes the report of every example with `efect modeler` and tests each as a curator with
another seed. `uv run examples/build.py` writes the models and the index from their Antimony
text.

## Differences to the publication

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative. Firing
  the net rate in reverse (`--negative-propensity reverse`) would run the reaction as the
  publication writes it, but as another process, with less noise ([Net rates](cli.md#net-rates)).
- `lorenz` draws its initial values from distributions. The publication runs it with a
  stochastic simulation, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not 1001, which keeps a report below a megabyte.
- The three BioModels cases of the publication are missing, see below.

## Cases of the publication which are not included

The publication tests three models of BioModels with a stochastic simulation. None of them is
an example here, because none runs as a model of particles. Each was run with `efect simulate`
(seed 0, the variables and the end of the publication, 51 times) on the model as BioModels
serves it, with both settings of the [negative propensity](cli.md#net-rates). The replicate 0
ends with these errors of the engine:

| case | variables, end | `error` (default) | `reverse` |
|---|---|---|---|
| Liu2012, cell cycle, [MODEL2004140002](https://www.ebi.ac.uk/biomodels/MODEL2004140002) | `X`, `V`, `Y`, `Z`, `YT`, `Mx`, `My`, `Mz` to 1800 | at t = 0.2756: `the propensity of the reaction reaction_for_Y is -6.000923076923076` | at t = 1.537: `the reaction reaction_for_Mx_consumption takes the amount of Mx from 0.40000000000000036 to -0.5999999999999996: its kinetic law does not vanish with its reactant` |
| Lo2005, blood coagulation, [MODEL1805160001](https://www.ebi.ac.uk/biomodels/MODEL1805160001) | `TF`, `TF_VII`, `VII`, `TF_VIIa`, `VIIa` to 1200 | at t = 3.449: `the reaction R01_forward takes the amount of VII from 0.00000001 to -0.99999999: its kinetic law does not vanish with its reactant` | the same error |
| Banerjee2008, immunotherapy, [MODEL2001130001](https://www.ebi.ac.uk/biomodels/MODEL2001130001) | `x`, `y`, `z` to 10 | at t = 1.575: `the reaction Removal_of_the_interleukin_production takes the amount of z from 0.005 to -0.995: its kinetic law does not vanish with its reactant` | the same error |

The reason is the same for all three. They are models of rate equations whose amounts are on
the scale of concentrations: `VII` starts at 1e-8, `z` at 0.005, `Mx` at 6.4. A firing of the
method of Gillespie changes an amount by the stoichiometry of its reaction, one whole
particle, so the first firing which consumes such a species takes it below zero. The engine
ends the run there and does not clamp the amount. Firing a negative law in reverse does not
help: it removes the negative propensity of Liu2012, whose run then ends at the first such
firing, and the other two never have a negative propensity.

To run them, a model has to be converted to particle numbers with a system size `omega` (the
particles per unit of concentration, the volume times the constant of Avogadro for molar
units): every amount `x` becomes `omega * x`, and every kinetic law `v(x)` becomes
`omega * v(x / omega)`. The models do not state this size, and it sets the noise, so the
conversion would be a model of ours and not the one of BioModels. We do not bend the models;
they stay out until a conversion is part of the tools. The publication ran them with another
simulator, the Gillespie integrator of libRoadRunner
([`code/sim_lib.py`](https://github.com/tjsego/ssr_project_2024/blob/main/code/sim_lib.py)),
which simulates them as they are written, with amounts which leave the non-negative whole numbers.

The publication also has cases of stochastic differential equations and of agent based
models. They are no SBML models of reactions and are not included either; their results can
be tested from files ([`efect test`](cli.md#test)).
