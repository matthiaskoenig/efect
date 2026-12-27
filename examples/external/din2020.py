"""A stochastic epidemic model with quarantine as a generator of replicates.

The model is the stochastic differential equation of Din et al. 2020
(https://doi.org/10.1016/j.chaos.2020.110036) as the code of Sego et al. 2026
(https://doi.org/10.1038/s44260-026-00094-y) simulates it: the class `Din2020` of
`code/sde_models.py` and the notebook `notebooks/pandemic_din2020.ipynb` of
https://github.com/tjsego/ssr_project_2024. The susceptible `S`, the infected `I` and the
quarantined `Q` each have a noise in proportion to their value, and `N` is their sum:

    dS = (lam - beta S I / N - mu0 S) dt + noise_S S dW1
    dI = (beta S I / N - (gam + mu1 + mu0) I + sig Q) dt + noise_I I dW2
    dQ = (gam I - (mu0 + mu + sig) Q) dt + noise_Q Q dW3

The parameters, the initial values, the step and the end time are the ones of the case
"extinction" of the notebook. The method is the one of Euler and Maruyama, as there,
here for all replicates of a call at once.

    >>> import efect
    >>> from din2020 import TIMES, VARIABLES, generate
    >>> sde = efect.ExternalSimulator(generate, variables=VARIABLES, times=TIMES)
    >>> outcome = sde.modeler()
"""

from __future__ import annotations

import numpy as np

#: The variables of a replicate.
VARIABLES = ["S", "I", "Q", "N"]
#: The parameters of the case "extinction" (`Din2020.parameter_defaults`).
PARAMETERS = {
    "lam": 0.3,
    "beta": 0.5,
    "mu0": 0.2,
    "mu1": 0.2,
    "gam": 0.3,
    "sig": 0.2,
    "mu": 0.1,
    "noise_S": 0.5,
    "noise_I": 0.4,
    "noise_Q": 0.2,
}
#: The initial values of `S`, `I` and `Q`.
INITIAL = (0.9, 0.7, 0.5)
#: The step of the method (the notebook: "Not reported").
DT = 0.01
#: The number of steps: up to the time 10.
STEPS = 1000
#: The number of steps between two times of a replicate.
EVERY = 50
#: The simulation times of a replicate: 21 times from 0 to 10.
TIMES = np.arange(0, STEPS + 1, EVERY) * DT


def generate(
    rng: np.random.Generator, size: int, *, every: int = EVERY, **changes: float
) -> np.ndarray:
    """Simulates replicates of the model.

    Args:
        rng: The source of every random number.
        size: The number of replicates.
        every: The number of steps between two times of a replicate.
        **changes: Parameters which differ from `PARAMETERS`, by name.

    Returns:
        The values, of the shape (size, STEPS / every + 1, 4), at the times
        `numpy.arange(0, STEPS + 1, every) * DT`.
    """
    p = {**PARAMETERS, **changes}
    scale = np.sqrt(DT) * np.array([p["noise_S"], p["noise_I"], p["noise_Q"]])
    state = np.tile(np.array(INITIAL), (size, 1))
    total = state.sum(axis=1)
    values = np.empty((size, STEPS // every + 1, 4))
    values[:, 0, :3], values[:, 0, 3] = state, total
    for step in range(1, STEPS + 1):
        s, i, q = state.T
        infection = p["beta"] * s * i / total
        drift = np.stack(
            [
                p["lam"] - infection - p["mu0"] * s,
                infection - (p["gam"] + p["mu1"] + p["mu0"]) * i + p["sig"] * q,
                p["gam"] * i - (p["mu0"] + p["mu"] + p["sig"]) * q,
            ],
            axis=1,
        )
        change = drift * DT + state * scale * rng.standard_normal((size, 3))
        state = state + change
        # as in the publication, the sum is carried along by its own changes
        total = total + change.sum(axis=1)
        if step % every == 0:
            values[:, step // every, :3], values[:, step // every, 3] = state, total
    return values
