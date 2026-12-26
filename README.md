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
      100    0.629143    0.051320    0.783104     300
      200    0.443930    0.033481    0.544372     500
      400    0.315679    0.023928    0.387462     400
     3200    0.111699    0.009593    0.140479     400
    12428    0.056648    0.004129    0.069035     300  accepted
reproducible: EFECT sample size 12428, EFECT error 0.056648 +- 0.004129 (8.9 s)
report: efect_report.json

$ efect curator efect_report.json examples/seir/model.xml
reported:  sample size 6214, EFECT error 0.056648 +- 0.004129
curator:   sample size 12428, EFECT error 0.056369 +- 0.004225 (700 evaluations)
compared:  EFECT error 0.061383 (largest for V at the time 60)
p-value:   0.711840 at the significance level 0.05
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
