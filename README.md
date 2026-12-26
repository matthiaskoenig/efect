# efect

Reproducibility of stochastic simulations of SBML models with EFECT, the Empirical
Characteristic Function Equality Convergence Test
([Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)).

A stochastic simulation gives other numbers on every run. Its results are reproducible when
their distributions are. `efect` covers both sides of that:

- A **modeler** simulates replicates of a model until two halves of the sample agree
  (EFECT error: mean plus three standard deviations below 0.075) and publishes an **EFECT
  report**.
- A **curator** simulates a sample of their own and tests it against the report.

The web application runs both in the browser, with no server behind it:
<https://matthiaskoenig.github.io/efect/>.

The analysis is written in Rust. The replicates come from
[sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core): the stochastic simulation
algorithm of Gillespie, or deterministic simulations of models which draw from
distributions (SBML distrib). The reports are the JSON of
[libSSR](https://github.com/tjsego/libSSR), the reference implementation.

> First version. It builds against an unreleased branch of sbmlsim-core, see
> [docs/plans/efect.md](docs/plans/efect.md).

## Command line

```console
$ efect modeler examples/seir/model.xml --end 100 --steps 50
examples/seir/model.xml: 5 variables at 51 times
     size        mean       stdev   statistic   evals
      100    0.627550    0.049035    0.774653     200
      200    0.443922    0.034316    0.546871     400
      400    0.313479    0.021842    0.379006     700
     3200    0.111365    0.008022    0.135430     300
    11294    0.059038    0.004227    0.071718     200  accepted
reproducible: EFECT sample size 11294, EFECT error 0.059038 +- 0.004227 (6.4 s)
report: efect_report.json

$ efect curator efect_report.json examples/seir/model.xml
reported:  sample size 5647, EFECT error 0.059038 +- 0.004227
curator:   sample size 11294, EFECT error 0.059202 +- 0.004304 (500 evaluations)
compared:  EFECT error 0.056666 (largest for E at the time 6)
p-value:   1.000000 at the significance level 0.05
reproduced
```

`efect curator report.json --sample sample.csv` tests the results of another simulator,
`efect simulate`, `efect test`, `efect compare` and `efect validate` do the single steps.
The exit code is 0 for yes, 1 for a test which answers no and 2 for an error.

## Python

```python
import efect

simulator = efect.Simulator(open("model.xml").read(), times=[0, 10, 20, 50])
outcome = efect.modeler(simulator)
outcome.report.write("efect_report.json")
```

See [docs/python.md](docs/python.md); the functions take numpy arrays, so the results of any
simulator are analysed.

## Browser

`js/` is the analysis as a WebAssembly module with a JavaScript wrapper, `web/` the
application which runs modeler and curator in a page with no server
([docs/web.md](docs/web.md)).

## Repository

| path | content |
|---|---|
| `crates/core` | the EFECT analysis |
| `crates/sim` | replicates of SBML models with sbmlsim-core |
| `crates/cli` | the command line `efect` |
| `crates/python`, `python/` | the Python package |
| `crates/wasm`, `js/` | the WebAssembly module and its wrapper |
| `web/` | the web application |
| `examples/` | the models of the paper with their reports |

## Development

```console
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
node js/build.mjs && (cd js && npm test)
```

## License

MIT. The examples are from <https://github.com/tjsego/ssr_project_2024> (MIT).

## Citation

Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and reproducible stochastic
simulations across disciplines. npj Complexity (2026).
<https://doi.org/10.1038/s44260-026-00094-y>
