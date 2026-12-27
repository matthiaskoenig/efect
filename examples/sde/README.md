# sde-core as an external simulator

A stochastic model which efect does not simulate itself. The package
[sde-core](https://github.com/matthiaskoenig/sde) simulates the trajectories of a
stochastic differential equation, and `efect.ExternalSimulator.indexed` runs the three
tests on them. The documentation describes it
([External simulators](../../docs/external.md)).

The model is the epidemic with quarantine of
[Din et al. 2020](https://doi.org/10.1016/j.chaos.2020.110036), a case of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y) (`Din2020` in
`code/sde_models.py` and the notebook `notebooks/pandemic_din2020.ipynb` of
<https://github.com/tjsego/ssr_project_2024>). The parameters, the initial values, the
step 0.01 and the end time 10 are the ones of the case "extinction" of the notebook. The
method is the one of Euler and Maruyama.

| file | content |
|---|---|
| `din2020.xml` | the model as SBML with the stochastic terms in the annotation of sde-core |
| `din2020_sde.py` | `simulator(seed, **values)`: the external simulator of the model |
| `run.py` | runs the modeler and the curator of the three tests and writes the files below |
| `efect_report.json`, `ks_report.json`, `joint_report.json` | the reports of the seed 0 |
| `results.json` | the sample sizes, the verdicts of a curator with the seed 1, and the EFECT error by sample size beside the one the notebook prints |

```python
import efect
from din2020_sde import simulator

outcome = efect.modeler(simulator())
outcome.report.write("efect_report.json")
```

sde-core needs Python 3.13 or newer (`pip install sde-core efect`). In this repository
`uv sync` installs it with the group `examples`.

```bash
uv run python examples/sde/run.py      # the reports and results.json, 40 seconds on 20 threads
uv run scripts/external_figures.py     # the figures of the documentation
```

The digits of sde-core can differ between platforms and versions, so a run elsewhere can
write reports with other digits, which a curator reproduces all the same. The example is
not in `index.json`, which lists the SBML models of the web application and the command
line.
