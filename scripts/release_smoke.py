"""The check of an installed distribution of the python package, before it is published.

    python -I scripts/release_smoke.py <version> <model.xml>

Run with the python of an environment the wheel or the source distribution is installed
in, from a directory outside the checkout: the package is the installed one, of the
expected version, a modeler simulates the model until its results are reproducible, and
the modelers of the tests `ks` and `joint` write reports which read back as written.
"""

import sys
from pathlib import Path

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


if __name__ == "__main__":
    main(*sys.argv[1:])
