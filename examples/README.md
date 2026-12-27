# Examples

The test cases of [Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) from
<https://github.com/tjsego/ssr_project_2024> (MIT license) as SBML models which carry their
own randomness, its three cases of BioModels as BioModels serves them (CC0), and two models
of our own (`immigration_death` and `dosing`).

| example | randomness | method |
|---|---|---|
| `immigration_death`, `seir`, `chain` | the firings of reactions | `gillespie` |
| `dosing` | the firings of reactions, with an event which gives a second dose at the time 12 | `gillespie` |
| [`banerjee2008`](banerjee2008/README.md), [`liu2012`](liu2012/README.md), [`lo2005`](lo2005/README.md) | the firings of reactions of a model of rate equations of BioModels, run as a model of particles with a system size; `liu2012` fires its net rates in reverse | `gillespie` |
| `chain_parameter`, `sir`, `bistable`, `bistable_threshold`, `oscillator`, `pendulum_*`, `lorenz`, `coinfection` | a parameter or initial value from a distribution (SBML distrib) | `deterministic` |

Two more directories hold a model which efect does not simulate itself, a stochastic
differential equation of the publication: [`sde`](sde/README.md) simulates it with the
package sde-core and holds its reports, and [`external`](external/README.md) has it as a
generator in numpy.

Each directory of the table holds `model.xml`, the report `efect_report.json` and `tests.json`, the
sample sizes tested on the way to it. `index.json` lists the examples with their setup: the
method, the variables, the times, the seed and the settings of the method of Gillespie which
are not the default, `negative_propensity` (`reverse`) and `system_size`. The reports, the
web application and a curator read the setup from there, so a report is tested with the
settings it was written with.

- `uv run examples/build.py` writes the models and the index from their Antimony text. The
  three models of BioModels are not written: `model.xml` is the file BioModels serves,
  unchanged, and the script holds its SHA-256 (`--fetch` downloads the files again).
- `examples/reports.sh path/to/efect` writes the reports with the command line and tests
  each as a curator with another seed and the settings of the example.

The three models of BioModels have a README each with the source, the identifier and the
licence of the model, the publication it is from, and the reasons of its setup:

| example | model | system size | negative propensity | end |
|---|---|---:|---|---:|
| [`banerjee2008`](banerjee2008/README.md) | Banerjee 2008, `MODEL2001130001` | 200 | `error` | 10 |
| [`liu2012`](liu2012/README.md) | Liu et al. 2012, `MODEL2004140002` | 10 | `reverse` | 100 |
| [`lo2005`](lo2005/README.md) | Lo et al. 2005, `MODEL1805160001` | 1e10 | `error` | 1200 |

They are models of rate equations with amounts on the scale of concentrations. The system
size is the number of particles which one unit of their amounts stands for: the smallest one
for which the initial amounts are whole numbers of particles. No model states it, and it
sets the noise, so a report is the one of the model with this system size.

Differences to the paper:

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative. A net
  rate which fires in reverse (`--negative-propensity reverse`) is another process, with less
  noise.
- `lorenz` draws its initial values from distributions. The paper runs it with the
  stochastic simulation of roadrunner, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not at the 100 to 2000 of the paper, which keeps
  a report of up to five variables at about a megabyte (`liu2012` 1.7 MB, `lo2005` with its
  34 variables 6.4 MB).
- The three BioModels cases run with a system size, which the paper does not use: it ran the
  models as they are written with the Gillespie integrator of libRoadRunner, where a firing
  changes an amount like 0.005 by one whole unit. `liu2012` also fires its net rates in
  reverse, which is an interpretation and not exact there, and ends at 100 instead of 1800,
  since the file has no cell division and its amounts and firings grow exponentially. The
  documentation has the details
  ([Examples](https://matthiaskoenig.github.io/efect/docs/examples/#the-cases-of-biomodels)).
