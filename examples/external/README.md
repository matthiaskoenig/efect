# An external simulator

A stochastic model which efect does not simulate itself: the generator of its replicates is
a Python function, and `efect.ExternalSimulator` runs the three tests on it. The
documentation describes it ([External simulators](../../docs/external.md)).

The model is the stochastic differential equation of an epidemic with quarantine of
[Din et al. 2020](https://doi.org/10.1016/j.chaos.2020.110036) as the code of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) simulates it: the class
`Din2020` in `code/sde_models.py` and the notebook `notebooks/pandemic_din2020.ipynb` of
<https://github.com/tjsego/ssr_project_2024> (MIT license). The parameters, the initial
values, the step 0.01 and the end time 10 are the ones of the case "extinction" of the
notebook. The method is the one of Euler and Maruyama.

| file | content |
|---|---|
| `din2020.py` | the generator `generate(rng, size)` with the variables, the times and the parameters |
| `run.py` | runs the modeler and the curator of the three tests and writes the files below |
| `efect_report.json`, `ks_report.json`, `joint_report.json` | the reports of the seed 0 |
| `results.json` | the sample sizes, the verdicts of a curator with the seed 1, and the EFECT error by sample size beside the one the notebook prints |

```python
import efect
from din2020 import TIMES, VARIABLES, generate

sde = efect.ExternalSimulator(generate, variables=VARIABLES, times=TIMES)
outcome = sde.modeler()
outcome.report.write("efect_report.json")
```

```bash
python examples/external/run.py        # the reports and results.json, 30 seconds on 20 threads
uv run scripts/external_figures.py     # the figures of the documentation
```

The example is not in `index.json`, which lists the SBML models of the web application and
the command line.
