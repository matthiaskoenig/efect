"""efect: the reproducibility of stochastic simulations.

EFECT, the empirical characteristic function equality convergence test (Sego et al.
2026, https://doi.org/10.1038/s44260-026-00094-y), quantifies whether the results of a
stochastic simulation are reproducible. Two samples of results are compared through
their empirical characteristic functions (ECFs): the EFECT error is the largest distance
of the ECFs over the transform variable, the simulation times and the variables.

- `Sample` holds the results: one value per replicate, time and variable.
- `test_reproducibility` samples the EFECT error of random halves of one sample.
- `modeler` grows a sample until it is reproducible and gives its `EfectReport`.
- `compare` tests whether an independent sample reproduces a report.
- `modeler(..., test="ks")` and `modeler(..., test="joint")` compare the empirical
  distribution functions of every cell, or of projections of whole replicates, in place
  of the ECFs: their reports are a `KsReport` and a `JointReport`, which `compare` takes
  as well.
- `Simulator` simulates the replicates of an SBML model with sbmlsim-core.
- `ExternalSimulator` does the same for a generator of replicates written in Python.

The analysis works on numbers, whatever produced them: the results of any simulator are
analysed from numpy arrays of the shape (replicates, times, variables).

Example:
    >>> import efect
    >>> simulator = efect.Simulator("model.xml", times=[0, 5, 10])
    >>> outcome = efect.modeler(simulator)
    >>> outcome.accepted
    True
    >>> outcome.report.write("model.efect.json")
"""

from __future__ import annotations

from importlib.metadata import PackageNotFoundError, version

from efect._core import (
    EFECT_LEVEL,
    EFECT_VERSION,
    Comparison,
    DistributionOutcome,
    Edf,
    EfectReport,
    ErrorSample,
    JointComparison,
    JointReport,
    KsComparison,
    KsReport,
    ModelerOutcome,
    PowerLaw,
    Sample,
    Simulator,
    SizeTest,
    compare,
    compare_samples,
    ecf,
    ecf_compare,
    efect_error,
    energy_distance,
    final_value,
    get_threads,
    halves_error,
    holm,
    ks_p_value,
    ks_statistic,
    modeler,
    p_value,
    read_report,
    sample_size,
    set_threads,
    test_reproducibility,
)
from efect._external import ExternalSimulator

__all__ = [
    "EFECT_LEVEL",
    "EFECT_VERSION",
    "Comparison",
    "DistributionOutcome",
    "Edf",
    "EfectReport",
    "ErrorSample",
    "ExternalSimulator",
    "JointComparison",
    "JointReport",
    "KsComparison",
    "KsReport",
    "ModelerOutcome",
    "PowerLaw",
    "Sample",
    "Simulator",
    "SizeTest",
    "__version__",
    "compare",
    "compare_samples",
    "ecf",
    "ecf_compare",
    "efect_error",
    "energy_distance",
    "final_value",
    "get_threads",
    "halves_error",
    "holm",
    "ks_p_value",
    "ks_statistic",
    "modeler",
    "p_value",
    "read_report",
    "sample_size",
    "set_threads",
    "test_reproducibility",
]

try:
    __version__: str = version("efect")
except (
    PackageNotFoundError
):  # pragma: no cover - only when run from a source tree uninstalled
    __version__ = "0.0.0"
"""The version of this package."""
