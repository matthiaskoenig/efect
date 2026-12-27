"""Runs the example of sde-core as an external simulator and writes its reports.

    python examples/sde/run.py

A modeler runs the three tests on the model of `din2020_sde.py` and writes
`efect_report.json`, `ks_report.json` and `joint_report.json` beside this file. A
curator tests each report with the seed 1, once with the model and once with the model
of the transmission rate `beta` of 0.6 in place of 0.5. `results.json` holds the sample
sizes, the verdicts of the curator and the EFECT error of the sample sizes of the
publication at every step of the simulation, which `scripts/external_figures.py` draws.
"""

from __future__ import annotations

import json
from itertools import accumulate
from pathlib import Path

import numpy as np
import sde
from din2020_sde import DT, simulator

import efect

HERE = Path(__file__).resolve().parent
#: The transmission rate of the model which a curator must not accept.
CHANGED = 0.6
#: The number of steps of the method up to the time 10.
STEPS = 1000
#: The EFECT error of the publication: the mean and the standard deviation of the case
#: "extinction" by sample size, as printed in `notebooks/pandemic_din2020.ipynb` of
#: https://github.com/tjsego/ssr_project_2024. The size is the one of a half: the test
#: for reproducibility ran on twice as many replicates.
PUBLICATION = {
    10: (1.4771119188892428, 0.05868347119558217),
    50: (0.7020854792261175, 0.038055041693526796),
    100: (0.4984055654484102, 0.027231381343921914),
    500: (0.22526320443123168, 0.01188466522876333),
    1000: (0.1582045954842288, 0.00840271332703549),
    5000: (0.07104791103626074, 0.003998395704962941),
    10000: (0.05036617587381738, 0.0024820387523811),
}


def curator(report: object, simulator: efect.ExternalSimulator) -> dict:
    """The test of a curator of a report with the replicates of a simulator."""
    factor = 2 if isinstance(report, efect.EfectReport) else 1
    result = efect.compare(report, simulator.sample(factor * report.sample_size))
    return {"reproduced": result.reproduced, "p_value": result.p_value}


def main() -> None:
    """Writes the reports and `results.json`."""
    model = simulator()
    own = simulator(seed=1)
    changed = simulator(seed=1, beta=CHANGED)
    tests = {}
    for test in ("efect", "ks", "joint"):
        outcome = efect.modeler(model, test=test)
        report = outcome.report
        report.write(HERE / f"{test}_report.json")
        tests[test] = {
            "accepted": outcome.accepted,
            "sample_size": outcome.sample.size,
            "report_sample_size": report.sample_size,
            "curator": curator(report, own),
            "curator_changed": curator(report, changed),
        }
        if test == "efect":
            tests[test]["sizes"] = [
                {"size": t.size, "mean": t.mean, "stdev": t.stdev}
                for t in outcome.tests
            ]

    # the publication tests the values of every step. The times are the sums of the
    # steps, so that sde-core takes exactly one step from one time to the next
    steps = simulator(times=np.array(list(accumulate([DT] * STEPS, initial=0.0))))
    errors = []
    for size, (mean, stdev) in PUBLICATION.items():
        sample = efect.test_reproducibility(steps.sample(2 * size))
        errors.append(
            {
                "size": size,
                "mean": sample.mean,
                "stdev": sample.sample_stdev,
                "publication_mean": mean,
                "publication_stdev": stdev,
            }
        )
    results = {
        "simulator": f"sde-core {sde.__version__}",
        "changed": {"beta": CHANGED},
        "tests": tests,
        "errors": errors,
    }
    (HERE / "results.json").write_text(json.dumps(results, indent=1) + "\n")


if __name__ == "__main__":
    main()
