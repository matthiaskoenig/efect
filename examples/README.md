# Examples

The test cases of [Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) from
<https://github.com/tjsego/ssr_project_2024> (MIT license) as SBML models which carry their
own randomness, and one model of our own (`immigration_death`).

| example | randomness | method |
|---|---|---|
| `immigration_death`, `seir`, `chain` | the firings of reactions | `gillespie` |
| `chain_parameter`, `sir`, `bistable`, `bistable_threshold`, `oscillator`, `pendulum_*`, `lorenz`, `coinfection` | a parameter or initial value from a distribution (SBML distrib) | `deterministic` |

Each directory holds `model.xml`, the report `efect_report.json` and `tests.json`, the
sample sizes tested on the way to it. `index.json` lists the examples with their variables
and times; the web application reads it.

- `uv run examples/build.py` writes the models and the index from their Antimony text.
- `examples/reports.sh path/to/efect` writes the reports with the command line and tests
  each as a curator with another seed.

Differences to the paper:

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative.
- `lorenz` draws its initial values from distributions. The paper runs it with the
  stochastic simulation of roadrunner, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not 1001, which keeps a report below a megabyte.
- The three BioModels cases are missing: they are written in concentrations for
  differential equations, and the method of Gillespie of sbmlsim-core refuses the negative
  amounts they lead to.
