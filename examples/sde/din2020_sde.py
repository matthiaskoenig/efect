"""The epidemic model of Din et al. 2020, simulated by sde-core, as an external simulator.

The model `din2020.xml` is SBML with the annotation of stochastic terms of sde-core
(https://github.com/matthiaskoenig/sde, `pip install sde-core`, Python 3.13 or newer).
sde-core integrates it with the method of Euler and Maruyama and has one stream of
random numbers per trajectory, so `efect.ExternalSimulator.indexed` asks it for
replicates by their index:

    >>> import efect
    >>> from din2020_sde import simulator
    >>> outcome = efect.modeler(simulator())
"""

from __future__ import annotations

import re
from pathlib import Path

import numpy as np
import sde

import efect

#: The model as SBML: the equations, the parameters of the case "extinction" of
#: Sego et al. 2026 and the initial values.
MODEL = (Path(__file__).resolve().parent / "din2020.xml").read_text(encoding="utf-8")
#: The variables of a replicate: the states of the model.
VARIABLES = ["S", "I", "Q", "N"]
#: The simulation times of a replicate: 21 times from 0 to 10.
TIMES = np.linspace(0.0, 10.0, 21)
#: The step of the method of Euler and Maruyama.
DT = 0.01


def model(**values: float) -> str:
    """The model with other values of parameters, by their id."""
    xml = MODEL
    for name, value in values.items():
        xml, count = re.subn(
            rf'(<parameter id="{name}" [^>]*value=")[^"]*', rf"\g<1>{value!r}", xml
        )
        if count != 1:
            raise ValueError(f"the model has no parameter {name}")
    return xml


def simulator(
    seed: int = 0, times: np.ndarray = TIMES, **values: float
) -> efect.ExternalSimulator:
    """The external simulator of the model.

    Args:
        seed: The seed of the replicates.
        times: The simulation times.
        **values: Values of parameters which differ from the model, by their id.

    Returns:
        The simulator of the variables `VARIABLES` at the times.
    """
    xml = model(**values)

    def generate(first: int, size: int, seed: int) -> np.ndarray:
        trajectories = sde.simulate_array(
            xml,
            times=times,
            variables=VARIABLES,
            trajectories=size,
            first_trajectory=first,
            seed=seed,
            dt=DT,
        )
        # sde-core orders the values (trajectories, variables, times)
        return np.asarray(trajectories).transpose(0, 2, 1)

    return efect.ExternalSimulator.indexed(
        generate, variables=VARIABLES, times=times, seed=seed
    )
