<!-- Written by scripts/examples_doc.py from examples/: do not edit by hand. -->

# Examples

The repository holds 17 examples in [`examples/`](https://github.com/matthiaskoenig/efect/tree/main/examples): the test cases of
[Sego et al. 2026](references.md#sego2026) from
[tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024) (MIT license) as SBML
models which carry their own randomness, its three cases of BioModels
([Malik-Sheriff et al. 2020](references.md#maliksheriff2020)) as BioModels serves them (`banerjee2008`, `liu2012` and `lo2005`, CC0), and two models of our own
(`immigration_death` and `dosing`, which shows an event in a stochastic simulation). The
model `chain` is the example model of tellurium ([Choi et al. 2018](references.md#choi2018)). Each
has its model `model.xml`, the EFECT report `efect_report.json` which the command line wrote,
and `tests.json`, the sample sizes tested on the way to it. Four of them also have the
reports of the [tests of distribution functions](#the-tests-of-distribution-functions). The
web application offers all of them: the name of an example opens it there.

The randomness of an example is either the firings of its reactions (the method `gillespie`,
[Gillespie 1976](references.md#gillespie1976); [Gillespie 1977](references.md#gillespie1977))
or a parameter or initial value which the model draws from a distribution (the SBML package
distrib, with the method `deterministic`). The three models of BioModels are models of rate
equations with amounts on the scale of concentrations: they run as models of particles with a
[system size](cli.md#system-size), see [The cases of BioModels](#the-cases-of-biomodels).

## Overview

Every example is compared at 51 times. The EFECT sample size is the size of the accepted
sample; its report holds half of it. The EFECT error is the mean and the standard deviation of
the error of two random halves of the accepted sample. The sizes are the ones of the default
[schedule](efect.md#the-search-for-the-sample-size): a pilot of 1000 replicates and the size
its test predicts.

| example | method | variables | EFECT sample size | EFECT error | sizes tested |
|---|---|---:|---:|---|---:|
| [`immigration_death`](#immigration_death) | gillespie | 1 | 10176 | 0.0582 ± 0.0056 | 2 |
| [`seir`](#seir) | gillespie | 5 | 11304 | 0.0594 ± 0.0046 | 2 |
| [`chain`](#chain) | gillespie | 4 | 11684 | 0.0564 ± 0.0057 | 2 |
| [`dosing`](#dosing) | gillespie | 2 | 11430 | 0.0551 ± 0.0059 | 2 |
| [`banerjee2008`](#banerjee2008) | gillespie | 3 | 11026 | 0.0566 ± 0.0051 | 2 |
| [`liu2012`](#liu2012) | gillespie | 8 | 12058 | 0.0585 ± 0.0047 | 2 |
| [`lo2005`](#lo2005) | gillespie | 34 | 12144 | 0.0547 ± 0.0056 | 2 |
| [`chain_parameter`](#chain_parameter) | deterministic | 4 | 9148 | 0.0530 ± 0.0064 | 2 |
| [`sir`](#sir) | deterministic | 4 | 9928 | 0.0527 ± 0.0062 | 2 |
| [`bistable`](#bistable) | deterministic | 2 | 9906 | 0.0541 ± 0.0058 | 2 |
| [`bistable_threshold`](#bistable_threshold) | deterministic | 2 | 9872 | 0.0565 ± 0.0054 | 2 |
| [`oscillator`](#oscillator) | deterministic | 2 | 10160 | 0.0584 ± 0.0050 | 2 |
| [`pendulum_speed`](#pendulum_speed) | deterministic | 2 | 9078 | 0.0540 ± 0.0064 | 2 |
| [`pendulum_angle`](#pendulum_angle) | deterministic | 2 | 9850 | 0.0545 ± 0.0067 | 2 |
| [`pendulum_parameter`](#pendulum_parameter) | deterministic | 2 | 10498 | 0.0534 ± 0.0060 | 2 |
| [`lorenz`](#lorenz) | deterministic | 3 | 9420 | 0.0605 ± 0.0047 | 2 |
| [`coinfection`](#coinfection) | deterministic | 5 | 9790 | 0.0530 ± 0.0067 | 2 |

## The examples

Every example has two figures. The first shows its first 1000 replicates over the time, for
every variable: the median, the band from the 5 % to the 95 % quantile and three single
replicates. The second shows the EFECT error of two random halves of the sample for every
size the modeler tested: its mean and its mean plus three standard deviations, which the
modeler compares with the threshold 0.075, and the law \(1/\sqrt{n}\) through the last
test, by which the modeler predicts the size from its pilot. The size at which the point is
below the threshold is the EFECT sample size.

### immigration_death

**Immigration and death.** A species with a constant production and a first order loss: its amount at every time has a Poisson distribution.

- Method `gillespie`, variables `X`, 51 times from 0 to 50, seed 0.
- Sizes tested: 1000, 10176. The last one is the EFECT sample size; the report holds 5088 replicates.
- EFECT error 0.058173 ± 0.005572, statistic 0.074890, from 400 evaluations.
- Source: efect.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=immigration_death).

![The first 1000 replicates of immigration_death over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of X](images/examples/immigration_death-trajectories.svg){ .figure }
![The EFECT error of immigration_death over the sample sizes 1000, 10176, with the threshold 0.075 and the power law of exponent -0.50](images/examples/immigration_death-error.svg){ .figure }

```bash
efect modeler examples/immigration_death/model.xml --end 50 --steps 50 -v X
```

### seir

**SEIR with virus.** A susceptible, exposed, infectious and recovered population with a virus which the infectious produce.

- Method `gillespie`, variables `S`, `E`, `I`, `R`, `V`, 51 times from 0 to 100, seed 0.
- Sizes tested: 1000, 11304. The last one is the EFECT sample size; the report holds 5652 replicates.
- EFECT error 0.059358 ± 0.004604, statistic 0.073172, from 600 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=seir).

![The first 1000 replicates of seir over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, E, I, R, V](images/examples/seir-trajectories.svg){ .figure }
![The EFECT error of seir over the sample sizes 1000, 11304, with the threshold 0.075 and the power law of exponent -0.50](images/examples/seir-error.svg){ .figure }

```bash
efect modeler examples/seir/model.xml --end 100 --steps 50 -v S -v E -v I -v R -v V
```

### chain

**Reaction chain.** A chain of four species with a reversible step, the example model of tellurium, in particle numbers.

- Method `gillespie`, variables `S1`, `S2`, `S3`, `S4`, 51 times from 0 to 50, seed 0.
- Sizes tested: 1000, 11684. The last one is the EFECT sample size; the report holds 5842 replicates.
- EFECT error 0.056358 ± 0.005651, statistic 0.073310, from 200 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=chain).

![The first 1000 replicates of chain over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S1, S2, S3, S4](images/examples/chain-trajectories.svg){ .figure }
![The EFECT error of chain over the sample sizes 1000, 11684, with the threshold 0.075 and the power law of exponent -0.50](images/examples/chain-error.svg){ .figure }

```bash
efect modeler examples/chain/model.xml --end 50 --steps 50 -v S1 -v S2 -v S3 -v S4
```

### dosing

**Dosing with an event.** A drug in molecule numbers which is absorbed from a depot and eliminated: an event gives the second dose at the time 12, in a stochastic simulation.

- Method `gillespie`, variables `depot`, `central`, 51 times from 0 to 24, seed 3.
- Sizes tested: 1000, 11430. The last one is the EFECT sample size; the report holds 5715 replicates.
- EFECT error 0.055064 ± 0.005924, statistic 0.072836, from 400 evaluations.
- Source: efect.
- The seed is 3 and not the 0 of the other examples. With the seed 0 the reports of the tests `ks` and `joint` are not reproduced by the curator of the seed 1, the first one a reader tries: a rejection by chance, which a test of the level 0.05 makes at about that rate, and an example should not start with one. The curators of the seeds 1 to 20 reproduce the three reports of the seed 3.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=dosing).

![The first 1000 replicates of dosing over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of depot, central](images/examples/dosing-trajectories.svg){ .figure }
![The EFECT error of dosing over the sample sizes 1000, 11430, with the threshold 0.075 and the power law of exponent -0.50](images/examples/dosing-error.svg){ .figure }

```bash
efect modeler examples/dosing/model.xml --end 24 --steps 50 --seed 3 -v depot -v central
```

### banerjee2008

**Immunotherapy with IL-2 (Banerjee 2008).** Effector cells, tumor cells and interleukin-2, a model of rate equations of BioModels as it is served, run as a model of particles with the system size 200.

- Method `gillespie`, variables `x`, `y`, `z`, 51 times from 0 to 10, seed 0, system size 200.
- Sizes tested: 1000, 11026. The last one is the EFECT sample size; the report holds 5513 replicates.
- EFECT error 0.056595 ± 0.005095, statistic 0.071881, from 600 evaluations.
- Source: Banerjee 2008, https://doi.org/10.2478/v10006-008-0035-6, BioModels MODEL2001130001 (CC0); a case of Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- The [README of the example](https://github.com/matthiaskoenig/efect/tree/main/examples/banerjee2008) has its source, its licence and the reasons of its setup.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=banerjee2008).

![The first 1000 replicates of banerjee2008 over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of x, y, z](images/examples/banerjee2008-trajectories.svg){ .figure }
![The EFECT error of banerjee2008 over the sample sizes 1000, 11026, with the threshold 0.075 and the power law of exponent -0.50](images/examples/banerjee2008-error.svg){ .figure }

```bash
efect modeler examples/banerjee2008/model.xml --system-size 200 --end 10 --steps 50 -v x -v y -v z
```

### liu2012

**Eukaryotic cell cycle (Liu 2012).** The proteins and mRNAs of a cell cycle model in a growing volume, a model of rate equations of BioModels as it is served, run with the system size 10 and its net rates fired in reverse.

- Method `gillespie`, variables `X`, `V`, `Y`, `Z`, `YT`, `Mx`, `My`, `Mz`, 51 times from 0 to 100, seed 0, system size 10, negative propensity `reverse`.
- Sizes tested: 1000, 12058. The last one is the EFECT sample size; the report holds 6029 replicates.
- EFECT error 0.058537 ± 0.004670, statistic 0.072548, from 200 evaluations.
- Source: Liu et al. 2012, https://doi.org/10.1063/1.3677190, BioModels MODEL2004140002 (CC0); a case of Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- The [README of the example](https://github.com/matthiaskoenig/efect/tree/main/examples/liu2012) has its source, its licence and the reasons of its setup.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=liu2012).

![The first 1000 replicates of liu2012 over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of X, V, Y, Z, YT, Mx, My, Mz](images/examples/liu2012-trajectories.svg){ .figure }
![The EFECT error of liu2012 over the sample sizes 1000, 12058, with the threshold 0.075 and the power law of exponent -0.50](images/examples/liu2012-error.svg){ .figure }

```bash
efect modeler examples/liu2012/model.xml --system-size 10 --negative-propensity reverse --end 100 --steps 50 -v X -v V -v Y -v Z -v YT -v Mx -v My -v Mz
```

### lo2005

**Initiation of blood coagulation (Lo 2005).** The 34 species of the initiation of blood coagulation by tissue factor, a model of mass action in molar amounts of BioModels as it is served, run with the system size 1e10.

- Method `gillespie`, variables `TF`, `TF_VII`, `VII`, `TF_VIIa`, `VIIa`, `Xa`, `IIa`, `TF_VIIa_X`, `X`, `TF_VIIa_Xa`, `IX`, `TF_VIIa_IX`, `IXa`, `II`, `VIII`, `VIIIa`, `IXa_VIIIa`, `IXa_VIIIa_X`, `VIIIa_1_L`, `VIIIa_2`, `V`, `Va`, `Xa_Va`, `Xa_Va_II`, `mIIa`, `TFPI`, `Xa_TFPI`, `TF_VIIa_Xa_TFPI`, `ATIII`, `Xa_ATIII`, `mIIa_ATIII`, `IXa_ATIII`, `IIa_ATIII`, `TF_VIIa_ATIII`, 51 times from 0 to 1200, seed 0, system size 1e10.
- Sizes tested: 1000, 12144. The last one is the EFECT sample size; the report holds 6072 replicates.
- EFECT error 0.054676 ± 0.005578, statistic 0.071409, from 300 evaluations.
- Source: Lo et al. 2005, https://doi.org/10.1159/000089929, BioModels MODEL1805160001 (CC0); a case of Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- The [README of the example](https://github.com/matthiaskoenig/efect/tree/main/examples/lo2005) has its source, its licence and the reasons of its setup.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=lo2005).

![The first 1000 replicates of lo2005 over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of TF, TF_VII, VII, TF_VIIa, VIIa, Xa, IIa, TF_VIIa_X, X, TF_VIIa_Xa, IX, TF_VIIa_IX, IXa, II, VIII, VIIIa, IXa_VIIIa, IXa_VIIIa_X, VIIIa_1_L, VIIIa_2, V, Va, Xa_Va, Xa_Va_II, mIIa, TFPI, Xa_TFPI, TF_VIIa_Xa_TFPI, ATIII, Xa_ATIII, mIIa_ATIII, IXa_ATIII, IIa_ATIII, TF_VIIa_ATIII](images/examples/lo2005-trajectories.svg){ .figure }
![The EFECT error of lo2005 over the sample sizes 1000, 12144, with the threshold 0.075 and the power law of exponent -0.50](images/examples/lo2005-error.svg){ .figure }

```bash
efect modeler examples/lo2005/model.xml --system-size 1e10 --end 1200 --steps 50 -v TF -v TF_VII -v VII -v TF_VIIa -v VIIa -v Xa -v IIa -v TF_VIIa_X -v X -v TF_VIIa_Xa -v IX -v TF_VIIa_IX -v IXa -v II -v VIII -v VIIIa -v IXa_VIIIa -v IXa_VIIIa_X -v VIIIa_1_L -v VIIIa_2 -v V -v Va -v Xa_Va -v Xa_Va_II -v mIIa -v TFPI -v Xa_TFPI -v TF_VIIa_Xa_TFPI -v ATIII -v Xa_ATIII -v mIIa_ATIII -v IXa_ATIII -v IIa_ATIII -v TF_VIIa_ATIII
```

### chain_parameter

**Reaction chain with a random rate constant.** The reaction chain as differential equations, its first rate constant from a normal distribution.

- Method `deterministic`, variables `S1`, `S2`, `S3`, `S4`, 51 times from 0 to 50, seed 0.
- Sizes tested: 1000, 9148. The last one is the EFECT sample size; the report holds 4574 replicates.
- EFECT error 0.053001 ± 0.006445, statistic 0.072336, from 600 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=chain_parameter).

![The first 1000 replicates of chain_parameter over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S1, S2, S3, S4](images/examples/chain_parameter-trajectories.svg){ .figure }
![The EFECT error of chain_parameter over the sample sizes 1000, 9148, with the threshold 0.075 and the power law of exponent -0.50](images/examples/chain_parameter-error.svg){ .figure }

```bash
efect modeler examples/chain_parameter/model.xml --method deterministic --end 50 --steps 50 -v S1 -v S2 -v S3 -v S4
```

### sir

**SIR with virus.** A viral infection of susceptible cells, the infection rate from a normal distribution.

- Method `deterministic`, variables `S`, `I`, `R`, `V`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 9928. The last one is the EFECT sample size; the report holds 4964 replicates.
- EFECT error 0.052684 ± 0.006204, statistic 0.071297, from 800 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=sir).

![The first 1000 replicates of sir over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, I, R, V](images/examples/sir-trajectories.svg){ .figure }
![The EFECT error of sir over the sample sizes 1000, 9928, with the threshold 0.075 and the power law of exponent -0.50](images/examples/sir-error.svg){ .figure }

```bash
efect modeler examples/sir/model.xml --method deterministic --end 10 --steps 50 -v S -v I -v R -v V
```

### bistable

**Bistable system.** A system with two stable states, its initial value from a uniform distribution over both basins.

- Method `deterministic`, variables `y`, `z`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 9906. The last one is the EFECT sample size; the report holds 4953 replicates.
- EFECT error 0.054145 ± 0.005842, statistic 0.071671, from 400 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=bistable).

![The first 1000 replicates of bistable over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of y, z](images/examples/bistable-trajectories.svg){ .figure }
![The EFECT error of bistable over the sample sizes 1000, 9906, with the threshold 0.075 and the power law of exponent -0.50](images/examples/bistable-error.svg){ .figure }

```bash
efect modeler examples/bistable/model.xml --method deterministic --end 10 --steps 50 -v y -v z
```

### bistable_threshold

**Bistable system with a random threshold.** The bistable system, its unstable state from a normal distribution.

- Method `deterministic`, variables `y`, `z`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 9872. The last one is the EFECT sample size; the report holds 4936 replicates.
- EFECT error 0.056487 ± 0.005362, statistic 0.072572, from 500 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=bistable_threshold).

![The first 1000 replicates of bistable_threshold over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of y, z](images/examples/bistable_threshold-trajectories.svg){ .figure }
![The EFECT error of bistable_threshold over the sample sizes 1000, 9872, with the threshold 0.075 and the power law of exponent -0.50](images/examples/bistable_threshold-error.svg){ .figure }

```bash
efect modeler examples/bistable_threshold/model.xml --method deterministic --end 10 --steps 50 -v y -v z
```

### oscillator

**Oscillator with a random frequency.** A harmonic oscillator, its frequency from a normal distribution.

- Method `deterministic`, variables `Y`, `Z`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 10160. The last one is the EFECT sample size; the report holds 5080 replicates.
- EFECT error 0.058366 ± 0.004974, statistic 0.073289, from 500 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=oscillator).

![The first 1000 replicates of oscillator over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of Y, Z](images/examples/oscillator-trajectories.svg){ .figure }
![The EFECT error of oscillator over the sample sizes 1000, 10160, with the threshold 0.075 and the power law of exponent -0.50](images/examples/oscillator-error.svg){ .figure }

```bash
efect modeler examples/oscillator/model.xml --method deterministic --end 10 --steps 50 -v Y -v Z
```

### pendulum_speed

**Nonlinear pendulum with a random initial speed.** A nonlinear pendulum, its initial angular speed from a normal distribution.

- Method `deterministic`, variables `t`, `v`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 9078. The last one is the EFECT sample size; the report holds 4539 replicates.
- EFECT error 0.053988 ± 0.006402, statistic 0.073195, from 600 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=pendulum_speed).

![The first 1000 replicates of pendulum_speed over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of t, v](images/examples/pendulum_speed-trajectories.svg){ .figure }
![The EFECT error of pendulum_speed over the sample sizes 1000, 9078, with the threshold 0.075 and the power law of exponent -0.50](images/examples/pendulum_speed-error.svg){ .figure }

```bash
efect modeler examples/pendulum_speed/model.xml --method deterministic --end 10 --steps 50 -v t -v v
```

### pendulum_angle

**Nonlinear pendulum with a random initial angle.** A nonlinear pendulum, its initial angle from a normal distribution.

- Method `deterministic`, variables `t`, `v`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 9850. The last one is the EFECT sample size; the report holds 4925 replicates.
- EFECT error 0.054482 ± 0.006678, statistic 0.074514, from 300 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=pendulum_angle).

![The first 1000 replicates of pendulum_angle over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of t, v](images/examples/pendulum_angle-trajectories.svg){ .figure }
![The EFECT error of pendulum_angle over the sample sizes 1000, 9850, with the threshold 0.075 and the power law of exponent -0.50](images/examples/pendulum_angle-error.svg){ .figure }

```bash
efect modeler examples/pendulum_angle/model.xml --method deterministic --end 10 --steps 50 -v t -v v
```

### pendulum_parameter

**Nonlinear pendulum with a random parameter.** A nonlinear pendulum, its parameter from a normal distribution.

- Method `deterministic`, variables `t`, `v`, 51 times from 0 to 10, seed 0.
- Sizes tested: 1000, 10498. The last one is the EFECT sample size; the report holds 5249 replicates.
- EFECT error 0.053410 ± 0.005977, statistic 0.071343, from 300 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=pendulum_parameter).

![The first 1000 replicates of pendulum_parameter over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of t, v](images/examples/pendulum_parameter-trajectories.svg){ .figure }
![The EFECT error of pendulum_parameter over the sample sizes 1000, 10498, with the threshold 0.075 and the power law of exponent -0.50](images/examples/pendulum_parameter-error.svg){ .figure }

```bash
efect modeler examples/pendulum_parameter/model.xml --method deterministic --end 10 --steps 50 -v t -v v
```

### lorenz

**Lorenz system with random initial values.** The chaotic system of Lorenz, its three initial values from normal distributions.

- Method `deterministic`, variables `x`, `y`, `z`, 51 times from 0 to 5, seed 0.
- Sizes tested: 1000, 9420. The last one is the EFECT sample size; the report holds 4710 replicates.
- EFECT error 0.060510 ± 0.004660, statistic 0.074489, from 400 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024 (the system of the paper, with random initial values instead of a stochastic simulation, which has no meaning for its negative rates).
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=lorenz).

![The first 1000 replicates of lorenz over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of x, y, z](images/examples/lorenz-trajectories.svg){ .figure }
![The EFECT error of lorenz over the sample sizes 1000, 9420, with the threshold 0.075 and the power law of exponent -0.50](images/examples/lorenz-error.svg){ .figure }

```bash
efect modeler examples/lorenz/model.xml --method deterministic --end 5 --steps 50 -v x -v y -v z
```

### coinfection

**Coinfection of influenza and pneumococcus.** A viral infection with a bacterial coinfection which an event starts at day 7, the infection rate from a normal distribution.

- Method `deterministic`, variables `T`, `I1`, `I2`, `V`, `P`, 51 times from 0 to 18, seed 0.
- Sizes tested: 1000, 9790. The last one is the EFECT sample size; the report holds 4895 replicates.
- EFECT error 0.052997 ± 0.006692, statistic 0.073074, from 500 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=coinfection).

![The first 1000 replicates of coinfection over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of T, I1, I2, V, P](images/examples/coinfection-trajectories.svg){ .figure }
![The EFECT error of coinfection over the sample sizes 1000, 9790, with the threshold 0.075 and the power law of exponent -0.50](images/examples/coinfection-error.svg){ .figure }

```bash
efect modeler examples/coinfection/model.xml --method deterministic --end 18 --steps 50 -v T -v I1 -v I2 -v V -v P
```

## The tests of distribution functions

The examples [`immigration_death`](#immigration_death), [`seir`](#seir), [`dosing`](#dosing), [`bistable`](#bistable) also have the reports of the tests
[`ks` and `joint`](methods.md), `ks_report.json` and `joint_report.json`: of four examples
only, to keep the repository small. The sample size follows from the tolerance 0.05, the
level 0.05 and the number of distribution functions - of the test `ks` one per variable and
time, of the test `joint` one per direction and per cell without variance, after 1000
calibration replicates. A function is exact when its cell has at most 200 distinct values
and is stored at 200 quantiles otherwise. The difference of the halves is the largest
difference of a distribution function of the first and the second half of the sample, with
its p-value over all functions.

| example | test | sample size | functions | exact | difference of the halves | p-value | report [kB] |
|---|---|---:|---:|---:|---:|---:|---:|
| `immigration_death` | `ks` | 3050 | 51 | 51 | 0.0538 | 1.000 | 26 |
| `immigration_death` | `joint` | 3146 | 65 | 1 | 0.0470 | 1.000 | 296 |
| `seir` | `ks` | 3694 | 255 | 183 | 0.0482 | 1.000 | 226 |
| `seir` | `joint` | 3170 | 69 | 5 | 0.0656 | 0.150 | 302 |
| `dosing` | `ks` | 3326 | 102 | 102 | 0.0451 | 1.000 | 25 |
| `dosing` | `joint` | 3152 | 66 | 2 | 0.0546 | 1.000 | 297 |
| `bistable` | `ks` | 3326 | 102 | 1 | 0.0439 | 1.000 | 261 |
| `bistable` | `joint` | 3146 | 65 | 1 | 0.0509 | 1.000 | 300 |

The figure of an example shows the functions of its report of the test `ks` at the last time.

![The empirical distribution functions of X of the report of the test ks of immigration_death at the time 50](images/examples/immigration_death-edf.svg){ .figure }
![The empirical distribution functions of S, E, I, R, V of the report of the test ks of seir at the time 100](images/examples/seir-edf.svg){ .figure }
![The empirical distribution functions of depot, central of the report of the test ks of dosing at the time 24](images/examples/dosing-edf.svg){ .figure }
![The empirical distribution functions of y, z of the report of the test ks of bistable at the time 10](images/examples/bistable-edf.svg){ .figure }

```bash
efect modeler examples/seir/model.xml --end 100 --steps 50 --test ks -r ks_report.json
efect curator ks_report.json examples/seir/model.xml
```

## A model which is no SBML model

The examples above are SBML models, which efect simulates itself. The directory
[`examples/sde/`](https://github.com/matthiaskoenig/efect/tree/main/examples/sde)
has a model of another kind: the stochastic differential equations of an epidemic of
[Din et al. 2020](references.md#din2020), a case of the publication, simulated by the package
[sde-core](references.md#sdecore). efect tests its trajectories with the
same three tests. [External simulators](external.md#a-stochastic-differential-equation-with-sde-core)
shows the code and the results.

![The first 1000 replicates of the stochastic differential equations of Din et al. 2020 over the time: the median, the band from the 5 % to the 95 % quantile and three single replicates of S, I, Q and N](images/external/din2020-trajectories.svg){ .figure }

## Reproduce the reports

```bash
cargo build --release -p efect-cli
examples/reports.sh target/release/efect
```

writes the reports of every example with `efect modeler` and tests each as a curator with
another seed and the settings of the example. `uv run examples/build.py` writes the models
and the index from their Antimony text, and holds that the three models of BioModels are the
files BioModels serves (`--fetch` downloads them again).

## Differences to the publication

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative. Firing
  the net rate in reverse (`--negative-propensity reverse`) would run the reaction as the
  publication writes it, but as another process, with less noise ([Net rates](cli.md#net-rates)).
- `lorenz` draws its initial values from distributions. The publication runs it with a
  stochastic simulation, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not at the 100 to 2000 of the publication, which
  keeps a report of up to five variables at about a megabyte. The reports of `liu2012`
  (8 variables) and `lo2005` (34 variables) are 1.7 and 6.4 MB.
- The three models of BioModels run with a system size, and `liu2012` to another end, see
  below.

## The cases of BioModels

The publication tests three models of BioModels with a stochastic simulation. They are
examples here with the file BioModels serves, unchanged (`examples/build.py` holds its
SHA-256), and the README of each has its source, its licence and the reasons of its setup:

| example | model | variables, end | system size | negative propensity | the publication |
|---|---|---|---:|---|---|
| [`banerjee2008`](#banerjee2008) ([README](https://github.com/matthiaskoenig/efect/tree/main/examples/banerjee2008)) | [Banerjee 2008](references.md#banerjee2008), immunotherapy, [MODEL2001130001](https://www.ebi.ac.uk/biomodels/MODEL2001130001) | `x`, `y`, `z` to 10 | 200 | `error` | the same variables and end, 1000 times |
| [`liu2012`](#liu2012) ([README](https://github.com/matthiaskoenig/efect/tree/main/examples/liu2012)) | [Liu et al. 2012](references.md#liu2012), cell cycle, [MODEL2004140002](https://www.ebi.ac.uk/biomodels/MODEL2004140002) | the 8 species to 100 | 10 | `reverse` | the same variables to 1800, 1800 times |
| [`lo2005`](#lo2005) ([README](https://github.com/matthiaskoenig/efect/tree/main/examples/lo2005)) | [Lo et al. 2005](references.md#lo2005), blood coagulation, [MODEL1805160001](https://www.ebi.ac.uk/biomodels/MODEL1805160001) | the 34 species to 1200 | 1e10 | `error` | the same variables and end, 1200 times |

All three are models of rate equations whose amounts are on the scale of concentrations:
`VIIa` of `lo2005` starts at 1e-10, `z` of `banerjee2008` at 0.005, `Mx` of `liu2012` at 6.4.
A firing of the method of Gillespie changes an amount by the stoichiometry of its reaction,
one whole particle, so as models of particles they end with the first firing which takes such
an amount below zero; the engine does not clamp it. They run with a
[system size](cli.md#system-size) `omega`, the particles which one unit of the amounts stands
for: an amount `x` is `omega * x` particles, the propensity of a reaction is `omega` times
its kinetic law at the values of the model, and a firing changes `x` by the stoichiometry
over `omega`. The model is not changed and every value stays in its units.

- **The system size is a choice of ours.** No model states one, and it sets the noise. Each
  example has the smallest system size for which its initial amounts are whole numbers of
  particles (1 particle of `z`, 5 of `Mz`, 1 of `VIIa`); every multiple runs too, with firings
  in proportion. A report is the report of the model with this system size, and a curator
  needs it like the method, since a report does not hold it.
- **What is exact.** The simulation is the exact one of the scaled process. For `lo2005`,
  whose laws are mass action of the first order or of the second order in two different
  species, this is the process of the particles. The laws of `banerjee2008` and `liu2012` are
  no mass action, so their propensities are defined by this rule and by nothing else.
- **`liu2012` fires its net rates in reverse**, which is an interpretation and not exact
  there: the file has one reaction per rate equation, whose law is a synthesis minus a
  degradation with both active at once, so the firings which cancel are left out and the
  noise is smaller than the one of a model with a reaction per process
  ([Net rates](cli.md#net-rates)).
- **`liu2012` ends at 100, not at 1800.** The file has no cell division, so the volume and
  the amounts grow exponentially (`X` reaches 2e12 at 1800) and the firings with them. The
  example ends before the volume has doubled.

The publication ran the three models as they are written, without a system size, with the
Gillespie integrator of libRoadRunner
([`code/sim_lib.py`](https://github.com/tjsego/ssr_project_2024/blob/main/code/sim_lib.py)):
a firing changes an amount like 0.005 by one whole unit there, and the amounts leave the
non-negative numbers. Those runs are not repeated, and their reports are not comparable with
the ones here.

## Cases of the publication which are not included

The publication also has cases of stochastic differential equations and of agent based
models. They are no SBML models of reactions and are not examples; their results can be
tested from files ([`efect test`](cli.md#test)).
