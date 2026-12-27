# A generator in numpy

The smallest form of an external simulator: a function in Python which draws replicates
with numpy, and `efect.ExternalSimulator` around it. The documentation describes it
([External simulators](../../docs/external.md)).

`din2020.py` is the stochastic differential equation of an epidemic with quarantine of
[Din et al. 2020](https://doi.org/10.1016/j.chaos.2020.110036) with the method of Euler
and Maruyama, as the code of [Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)
simulates it (`Din2020` in `code/sde_models.py` of
<https://github.com/tjsego/ssr_project_2024>, MIT license). It is the model of the example
[`sde`](../sde/README.md), which simulates it with the package sde-core and holds the
reports.

```python
import efect
from din2020 import TIMES, VARIABLES, generate

simulator = efect.ExternalSimulator(generate, variables=VARIABLES, times=TIMES)
outcome = efect.modeler(simulator)
```
