"""The check of an installed distribution of the python package, before it is published.

    python -I scripts/release_smoke.py <version> <model.xml>

Run with the python of an environment the wheel or the source distribution is installed
in, from a directory outside the checkout: the package is the installed one, of the
expected version, a modeler simulates the model until its results are reproducible, the
modelers of the tests `ks` and `joint` write reports which read back as written, and a
modeler takes an external simulator, whose samples a curator of another seed reproduces.
"""

import sys
from pathlib import Path

import numpy as np

import efect


def main(version: str, model: str) -> None:
    """Check the version and the origin of the package and run a modeler on the model."""
    print(sys.version)
    print(f"efect {efect.__version__} from {efect.__file__}")
    if efect.__version__ != version:
        raise SystemExit(f"the version is {efect.__version__}, not {version}")
    if "site-packages" not in Path(efect.__file__).parts:
        raise SystemExit("the package is not the installed one")

    simulator = efect.Simulator(model, times=[0, 10, 20, 50])
    outcome = efect.modeler(simulator)
    print(outcome)
    if not outcome.accepted:
        raise SystemExit("no sample of the model was accepted as reproducible")
    report = outcome.report
    print(
        f"EFECT sample size {report.sample_size}, "
        f"EFECT error {report.error_metric_mean:.4f} +- {report.error_metric_stdev:.4f}"
    )
    if not 0 < report.error_metric_mean < 0.075:
        raise SystemExit(
            f"the EFECT error {report.error_metric_mean} is not below 0.075"
        )

    # the tests of distribution functions: the size follows from the tolerance, and the
    # report survives its JSON. No curator decides here, since a test at the level 0.05
    # rejects a reproducible model now and then.
    for test in ("ks", "joint"):
        report = efect.modeler(simulator, test=test).report
        print(report)
        if type(report).from_json(report.to_json()) != report:
            raise SystemExit(f"the report of the test {test} does not survive its JSON")

    # an external simulator: `efect.modeler` takes it as it takes a `Simulator`, and the
    # method of the simulator is the same call
    def walk(rng: np.random.Generator, size: int) -> np.ndarray:
        return np.cumsum(rng.normal(size=(size, 5, 1)), axis=1)

    def external(seed: int) -> efect.ExternalSimulator:
        return efect.ExternalSimulator(
            walk, variables=["W"], times=np.arange(5.0), seed=seed
        )

    outcome = efect.modeler(external(0), threshold=0.15)
    print(outcome)
    if not outcome.accepted:
        raise SystemExit("no sample of the external simulator was accepted")
    if external(0).modeler(threshold=0.15).report != outcome.report:
        raise SystemExit("the two spellings of the modeler differ")
    size = 2 * outcome.report.sample_size
    if not efect.compare(outcome.report, external(1).sample(size)).reproduced:
        raise SystemExit("a curator does not reproduce the external simulator")


if __name__ == "__main__":
    main(*sys.argv[1:])
