# Examples

The test cases of [Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) from
<https://github.com/tjsego/ssr_project_2024> (MIT license) as SBML models which carry their
own randomness, and two models of our own (`immigration_death` and `dosing`).

| example | randomness | method |
|---|---|---|
| `immigration_death`, `seir`, `chain` | the firings of reactions | `gillespie` |
| `dosing` | the firings of reactions, with an event which gives a second dose at the time 12 | `gillespie` |
| `chain_parameter`, `sir`, `bistable`, `bistable_threshold`, `oscillator`, `pendulum_*`, `lorenz`, `coinfection` | a parameter or initial value from a distribution (SBML distrib) | `deterministic` |

Each directory holds `model.xml`, the report `efect_report.json` and `tests.json`, the
sample sizes tested on the way to it. `index.json` lists the examples with their setup: the
method, the variables, the times, the seed and, where it is not the default `error`, the
`negative_propensity` of the method of Gillespie. The reports, the web application and a
curator read the setup from there, so a report is tested with the setting it was written
with. No example needs `reverse` so far.

- `uv run examples/build.py` writes the models and the index from their Antimony text.
- `examples/reports.sh path/to/efect` writes the reports with the command line and tests
  each as a curator with another seed.

Differences to the paper:

- A reaction with a net rate of two directions (`seir`: the virus, `chain`: the reversible
  step) is two reactions here, because the propensity of a reaction is not negative. A net
  rate which fires in reverse (`--negative-propensity reverse`) is another process, with less
  noise.
- `lorenz` draws its initial values from distributions. The paper runs it with the
  stochastic simulation of roadrunner, which has no meaning for its negative rates.
- The simulations are compared at 51 times, not 1001, which keeps a report below a megabyte.
- The three BioModels cases (Liu2012 `MODEL2004140002`, Lo2005 `MODEL1805160001`,
  Banerjee2008 `MODEL2001130001`) are missing. They are models of rate equations with amounts
  on the scale of concentrations, so a firing, which changes an amount by one particle, takes
  an amount below zero, with and without `--negative-propensity reverse`. They need a
  conversion to particle numbers with a system size, which the models do not state. The
  documentation has the error of each
  ([Examples](https://matthiaskoenig.github.io/efect/docs/examples/#cases-of-the-publication-which-are-not-included)).
