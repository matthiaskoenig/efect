<!-- Written by scripts/examples_doc.py from examples/: do not edit by hand. -->

# Examples

The repository holds 13 examples in [`examples/`](https://github.com/matthiaskoenig/efect/tree/main/examples): the test cases of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) from
[tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024) (MIT license) as SBML
models which carry their own randomness, and one model of our own (`immigration_death`). Each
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

### immigration_death

**Immigration and death.** A species with a constant production and a first order loss: its amount at every time has a Poisson distribution.

- Method `gillespie`, variables `X`, 51 times from 0 to 50, seed 0.
- Sizes tested: 100, 200, 400, 3200, 10320. The last one is the EFECT sample size; the report holds 5160 replicates.
- EFECT error 0.056901 ± 0.004742, statistic 0.071127, from 200 evaluations.
- Source: efect.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=immigration_death).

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

```bash
efect modeler examples/chain/model.xml --end 50 --steps 50 -v S1 -v S2 -v S3 -v S4
```

### chain_parameter

**Reaction chain with a random rate constant.** The reaction chain as differential equations, its first rate constant from a normal distribution.

- Method `deterministic`, variables `S1`, `S2`, `S3`, `S4`, 51 times from 0 to 50, seed 0.
- Sizes tested: 100, 200, 400, 3200, 9662. The last one is the EFECT sample size; the report holds 4831 replicates.
- EFECT error 0.052176 ± 0.006479, statistic 0.071613, from 300 evaluations.
- Source: Sego et al. 2026, https://github.com/tjsego/ssr_project_2024.
- [Open it in the web application](https://matthiaskoenig.github.io/efect/?example=chain_parameter).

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
  step) is two reactions here, because the propensity of a reaction is not negative.
- `lorenz` draws its initial values from distributions. The publication runs it with a
  stochastic simulation, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not 1001, which keeps a report below a megabyte.
- The three BioModels cases of the publication are missing: they are written in
  concentrations for differential equations, and the method of Gillespie of sbmlsim-core
  refuses the negative amounts they lead to.
