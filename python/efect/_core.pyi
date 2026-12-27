"""The types of the extension module, which is compiled from Rust.

The docstrings are the ones of the module itself (`crates/python/src/lib.rs`): a test
holds the two together.
"""

from collections.abc import Callable, Sequence
from os import PathLike
from typing import Literal, final

import numpy as np
import numpy.typing as npt

EFECT_LEVEL: int
EFECT_VERSION: int

@final
class Sample:
    """A sample of the results of a stochastic simulation.

    A sample holds one value per replicate, simulation time and variable. It starts empty
    and grows by replicates with `push`.

    Args:
        variables: The names of the variables, each once.
        times: The simulation times.

    Raises:
        ValueError: Without variables or times, with a repeated variable or a time which
            is not finite.
    """
    def __new__(cls, variables: list[str], times: npt.ArrayLike) -> Sample: ...
    @staticmethod
    def from_array(
        values: npt.ArrayLike, variables: list[str], times: npt.ArrayLike
    ) -> Sample:
        """The sample of the values of replicates.

        Args:
            values: The values, of the shape (replicates, times, variables).
            variables: The names of the variables, each once.
            times: The simulation times.

        Returns:
            The sample of the replicates in their order.

        Raises:
            ValueError: If the shape does not fit the variables and the times, or a value
                is not finite.
        """
    @staticmethod
    def from_csv(source: str | PathLike[str]) -> Sample:
        """Reads a sample of comma separated values.

        The text has the header `replicate,time,<variables>` and one row per replicate
        and time, the rows of a replicate together and in the order of the times.

        Args:
            source: The text, or the path of its file: a `str` of more than one line is
                the text, every other `str` and every `os.PathLike` is a path.

        Returns:
            The sample.

        Raises:
            ValueError: For a text of another header, a row which is no numbers, or
                replicates of different times.
            OSError: If the file cannot be read.
        """
    def to_csv(self, path: str | PathLike[str] | None = None) -> str | None:
        """The sample as comma separated values, which `from_csv` reads.

        Args:
            path: The file to write. Without, the text is returned.

        Returns:
            The text, or `None` if it was written to `path`.

        Raises:
            OSError: If the file cannot be written.
        """
    def push(self, values: npt.ArrayLike) -> None:
        """Appends replicates.

        Args:
            values: The values, of the shape (replicates, times, variables).

        Raises:
            ValueError: If the shape does not fit the sample, or a value is not finite.
        """
    def values(self) -> npt.NDArray[np.float64]:
        """The values of the sample.

        Returns:
            A new array of the shape (replicates, times, variables).
        """
    def subsample(self, start: int, stop: int) -> Sample:
        """The sample of the replicates from `start` up to `stop`.

        Args:
            start: The index of the first replicate.
            stop: The index after the last replicate.

        Returns:
            A new sample.

        Raises:
            ValueError: If the replicates are not ones of the sample.
        """
    def round(self, sig_figs: int) -> None:
        """Rounds every value to significant figures, in place.

        Samples of two simulators are compared at the precision of the coarser one.

        Args:
            sig_figs: The number of significant figures.
        """
    @property
    def size(self) -> int:
        """The number of replicates."""
    @property
    def variables(self) -> list[str]:
        """The names of the variables."""
    @property
    def times(self) -> npt.NDArray[np.float64]:
        """The simulation times, of the shape (times,)."""
    def __len__(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...

@final
class ErrorSample:
    """The evaluations of the EFECT error of a test for reproducibility."""
    @property
    def size(self) -> int:
        """The size of the sample which was tested."""
    @property
    def errors(self) -> npt.NDArray[np.float64]:
        """The evaluations in the order they were drawn, of the shape (evaluations,)."""
    @property
    def mean(self) -> float:
        """The mean of the evaluations."""
    @property
    def stdev(self) -> float:
        """The standard deviation of the evaluations (of the population, as a report states it)."""
    @property
    def sample_stdev(self) -> float:
        """The standard deviation of the evaluations as an estimate from a sample.

        It has the divisor `n - 1`, and the test of a curator uses it.
        """
    @property
    def change(self) -> float:
        """The relative change of the mean with the last increment of evaluations."""
    @property
    def converged(self) -> bool:
        """Whether the mean converged before the largest number of evaluations."""
    def __len__(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...

@final
class EfectReport:
    """An EFECT report: the data a modeler publishes with a model.

    With a report others test whether they reproduce the stochastic results of the model.
    Its JSON is the one of libSSR, so a report of either tool is read by the other.

    Args:
        variable_names: The names of the variables.
        simulation_times: The simulation times, of the shape (times,).
        sample_size: The size of the reported sample.
        ecf_evals: The ECF evaluations, of the shape (times, variables, evaluations, 2)
            with the real and the imaginary part last.
        ecf_tval: The final values of the transform variable, of the shape
            (times, variables).
        error_metric_mean: The mean of the EFECT error of the test for reproducibility.
        error_metric_stdev: The standard deviation of the EFECT error of the test for
            reproducibility.
        sig_figs: The significant figures of the results.
        level: The EFECT level.
        version: The EFECT version.

    Raises:
        ValueError: If the report is not complete and consistent.
    """
    def __new__(
        cls,
        variable_names: list[str],
        simulation_times: npt.ArrayLike,
        sample_size: int,
        ecf_evals: npt.ArrayLike,
        ecf_tval: npt.ArrayLike,
        error_metric_mean: float,
        error_metric_stdev: float,
        sig_figs: int,
        *,
        level: int = 0,
        version: int = 0,
    ) -> EfectReport: ...
    @staticmethod
    def from_sample(
        sample: Sample,
        *,
        error_metric_mean: float,
        error_metric_stdev: float,
        count: int = 100,
        periods: float = 5.0,
        sig_figs: int = 6,
    ) -> EfectReport:
        """The report of a sample.

        The sample is the reported one: a modeler reports the first half of the sample
        which passed the test for reproducibility, with the mean and the standard
        deviation of the EFECT error of that test. `modeler` does both.

        Args:
            sample: The reported sample.
            error_metric_mean: The mean of the EFECT error of the test for
                reproducibility.
            error_metric_stdev: The standard deviation of the EFECT error of the test for
                reproducibility.
            count: The number of evaluations of every ECF.
            periods: The number of periods of the domain of every ECF.
            sig_figs: The significant figures of the results.

        Returns:
            The report with the ECF of every variable at every time.

        Raises:
            ValueError: For an empty sample or values which are no report.
        """
    @staticmethod
    def from_json(text: str) -> EfectReport:
        """Reads the JSON text of a report.

        Args:
            text: The JSON text, as `to_json` or libSSR writes it.

        Returns:
            The report.

        Raises:
            ValueError: For a text which is no JSON of a complete and consistent report.
        """
    def to_json(self) -> str:
        """The JSON text of the report, in the form of libSSR.

        Returns:
            The JSON text. Its doubles are read back to the bit.
        """
    @staticmethod
    def read(path: str | PathLike[str]) -> EfectReport:
        """Reads the JSON file of a report.

        Args:
            path: The file.

        Returns:
            The report.

        Raises:
            ValueError: For a file which is no JSON of a complete and consistent report.
            OSError: If the file cannot be read.
        """
    def write(self, path: str | PathLike[str]) -> None:
        """Writes the JSON file of the report.

        Args:
            path: The file.

        Raises:
            OSError: If the file cannot be written.
        """
    @property
    def level(self) -> int:
        """The EFECT level."""
    @property
    def version(self) -> int:
        """The EFECT version."""
    @property
    def variable_names(self) -> list[str]:
        """The names of the variables."""
    @property
    def simulation_times(self) -> npt.NDArray[np.float64]:
        """The simulation times, of the shape (times,)."""
    @property
    def sample_size(self) -> int:
        """The size of the reported sample.

        It is half the size of the sample which passed the test for reproducibility.
        """
    @property
    def ecf_nval(self) -> int:
        """The number of evaluations of every ECF."""
    @property
    def ecf_evals(self) -> npt.NDArray[np.float64]:
        """The ECF evaluations.

        They have the shape (times, variables, evaluations, 2) with the real and the
        imaginary part last.
        """
    @property
    def ecf_tval(self) -> npt.NDArray[np.float64]:
        """The final values of the transform variable, of the shape (times, variables)."""
    @property
    def error_metric_mean(self) -> float:
        """The mean of the EFECT error of the test for reproducibility."""
    @property
    def error_metric_stdev(self) -> float:
        """The standard deviation of the EFECT error of the test for reproducibility."""
    @property
    def sig_figs(self) -> int:
        """The significant figures of the results."""
    def __eq__(self, other: object) -> bool: ...

@final
class Comparison:
    """The result of the test of a curator."""
    @property
    def error(self) -> float:
        """The EFECT error of the curator's half and the report."""
    @property
    def time(self) -> float:
        """The time of the largest distance of the ECFs."""
    @property
    def variable(self) -> str:
        """The variable of the largest distance of the ECFs."""
    @property
    def variable_errors(self) -> npt.NDArray[np.float64]:
        """The largest distance of the ECFs of every variable.

        They are in the order of the report and have the shape (variables,).
        """
    @property
    def p_value(self) -> float:
        """The probability of the error.

        It is the probability that the error is drawn from the distribution of the
        curator's test for reproducibility.
        """
    @property
    def alpha(self) -> float:
        """The significance level."""
    @property
    def reproduced(self) -> bool:
        """Whether the report is reproduced: the probability is not below the level."""
    @property
    def reproducibility(self) -> ErrorSample:
        """The curator's test for reproducibility."""

@final
class SizeTest:
    """The test for reproducibility of one size of the sample in the workflow of a modeler."""
    @property
    def size(self) -> int:
        """The size of the sample."""
    @property
    def mean(self) -> float:
        """The mean of the EFECT error."""
    @property
    def stdev(self) -> float:
        """The standard deviation of the EFECT error."""
    @property
    def evaluations(self) -> int:
        """The number of evaluations of the EFECT error."""
    @property
    def statistic(self) -> float:
        """The statistic of the convergence point: the mean plus the standard deviations."""
    @property
    def accepted(self) -> bool:
        """Whether the size is accepted: the statistic is below the threshold."""
    def __eq__(self, other: object) -> bool: ...

@final
class PowerLaw:
    """A power law `a * n**b` of the EFECT error over the size `n` of a sample."""
    @property
    def a(self) -> float:
        """The factor."""
    @property
    def b(self) -> float:
        """The exponent."""
    def at(self, n: float) -> float:
        """The value at a size.

        Args:
            n: The size of the sample.

        Returns:
            The value `a * n**b`.
        """
    def size_for(self, y: float) -> float | None:
        """The size at which the law reaches a value.

        Args:
            y: The value, e.g. the threshold of the convergence point.

        Returns:
            The size, or `None` for a law which does not decrease.
        """
    def __eq__(self, other: object) -> bool: ...

@final
class ModelerOutcome:
    """The outcome of the workflow of a modeler."""
    @property
    def tests(self) -> list[SizeTest]:
        """The tests of the sizes, in their order."""
    @property
    def accepted(self) -> bool:
        """Whether the last size was accepted: the sample is reproducible."""
    @property
    def report(self) -> EfectReport:
        """The report of the last size.

        It is the report of the accepted sample, or of the largest one when no size was
        accepted: its statistics tell how far it is from reproducible.
        """
    @property
    def sample(self) -> Sample:
        """The sample of the last size, rounded to the significant figures.

        The report holds the ECFs of its first half.
        """
    @property
    def errors(self) -> ErrorSample:
        """The evaluations of the EFECT error of the last size."""
    @property
    def power_law(self) -> PowerLaw | None:
        """The power law of the statistic over the sizes, with three sizes at least."""

@final
class Simulator:
    """A simulator of the replicates of an SBML model, on sbmlsim-core.

    The model is compiled once and its replicates are simulated in parallel. The
    replicate of an index has the same values in every call, whatever the number of
    threads and the replicates simulated before it. The replicates differ by the firings
    of the stochastic simulation of Gillespie, by the draws of the distributions of the
    initial assignments of the model (the package distrib of SBML), or by both.

    Args:
        sbml: The SBML model: its text, or the path of its file. A `str` which starts
            with `<` is the text, every other `str` and every `os.PathLike` is a path.
        times: The simulation times, ascending from the time 0 on, at which the model
            starts.
        method: `"gillespie"` for the stochastic simulation algorithm of Gillespie, or
            `"deterministic"` for the deterministic integration of a model whose initial
            assignments draw from distributions.
        variables: The variables: the id of a species for its amount and `[id]` for its
            concentration. Without, every species which reactions or rules change, as
            amounts.
        seed: The seed of the replicates.
        threads: The number of threads. Without, every CPU.
        values: Values set before the initialization of the model, by id.
        negative_propensity: What a negative kinetic law does with the method of
            Gillespie: `"error"` fails the replicate, `"reverse"` fires the reaction in
            its reverse direction with the absolute value of the law as its propensity.
            `"reverse"` runs a model which writes a reversible reaction as one net rate.
            It simulates the process of that net rate, which is the one of the two
            directions only where one of them vanishes: where the law is forward minus
            backward mass action the firings which cancel are left out, so the noise is
            smaller. A curator uses the setting of the modeler. The deterministic method
            ignores it.
        system_size: The system size of the method of Gillespie: the number of particles
            which one unit of the amounts of the model stands for, a positive and finite
            number. It runs a model of rate equations, whose amounts are on the scale of
            concentrations, as a model of particles: an amount `x` of the model is
            `system_size * x` particles, the propensity of a reaction is `system_size`
            times its kinetic law, and a firing changes an amount by the stoichiometry
            over `system_size`. Every value stays in the units of the model. The initial
            amounts must be whole numbers of particles. The simulation is the exact one
            of the particles for kinetic laws of the order 0 and 1, and differs from it
            by terms of the order `1 / system_size` for laws of a higher order. Without,
            the amounts of the model are the particles. A curator uses the setting of
            the modeler. The deterministic method ignores it.

    Raises:
        ValueError: If the setup is not usable, the model does not compile or the engine
            refuses the simulation, e.g. the method of Gillespie for a model with a rate
            rule.
        OSError: If the file of the model cannot be read.
    """
    def __new__(
        cls,
        sbml: str | PathLike[str],
        *,
        times: npt.ArrayLike,
        method: Literal["gillespie", "deterministic"] = "gillespie",
        variables: list[str] | None = None,
        seed: int = 0,
        threads: int | None = None,
        values: dict[str, float] | None = None,
        negative_propensity: Literal["error", "reverse"] = "error",
        system_size: float | None = None,
    ) -> Simulator: ...
    def replicates(self, start: int, stop: int) -> npt.NDArray[np.float64]:
        """Simulates replicates.

        Args:
            start: The index of the first replicate.
            stop: The index after the last replicate.

        Returns:
            The values of the replicates `start` up to `stop`, of the shape
            (stop - start, times, variables).

        Raises:
            ValueError: If `stop` is below `start`.
            RuntimeError: With the first replicate which fails.
        """
    def sample(self, size: int) -> Sample:
        """Simulates the sample of the first replicates.

        Args:
            size: The number of replicates.

        Returns:
            The sample of the replicates 0 up to `size`.

        Raises:
            RuntimeError: With the first replicate which fails.
        """
    @property
    def variables(self) -> list[str]:
        """The variables of the replicates."""
    @property
    def times(self) -> npt.NDArray[np.float64]:
        """The simulation times of the replicates, of the shape (times,)."""
    @property
    def throughput(self) -> dict[str, float | int | None]:
        """The work and the time of the simulations so far, measured around them.

        The keys are `threads`, `compile_seconds` (the model: loaded, compiled and
        prepared), `replicates`, `values` (one per replicate, time and variable),
        `simulation_seconds`, `replicates_per_second`, and `firings` and
        `firings_per_second` of the reactions with the method of Gillespie. A rate is
        `None` before a simulation, the firings are `None` for the deterministic method.
        """

def final_value(values: npt.ArrayLike, periods: float = 5.0) -> float:
    """The final value of the transform variable of the ECF of values.

    The ECF of values of the standard deviation `sigma` is evaluated up to
    `2 pi periods / sigma`, and up to 1 for values without variance.

    Args:
        values: The values of a variable at a time, of the shape (replicates,).
        periods: The number of periods of the domain.

    Returns:
        The final value of the transform variable.

    Raises:
        ValueError: Without values, or for a value which is not finite.
    """

def ecf(
    values: npt.ArrayLike,
    final_value: float | None = None,
    count: int = 100,
    periods: float = 5.0,
) -> npt.NDArray[np.float64]:
    """The empirical characteristic function (ECF) of values.

    The ECF of the values `x_1, ..., x_n` at the transform variable `tau` is the mean of
    `exp(i x_j tau)`. It is evaluated at `count` evenly spaced values of `tau` from 0 to
    the final value.

    Args:
        values: The values of a variable at a time, of the shape (replicates,).
        final_value: The final value of the transform variable. Without, the one of
            `final_value(values, periods)`.
        count: The number of evaluations.
        periods: The number of periods of the domain, for the final value.

    Returns:
        The evaluations, of the shape (count, 2): the real and the imaginary part of
        each, as libSSR gives them.

    Raises:
        ValueError: Without values or evaluations, or for a value which is not finite.
    """

def ecf_compare(a: npt.ArrayLike, b: npt.ArrayLike) -> float:
    """The error of two ECFs of the same evaluations: their largest distance.

    Args:
        a: The evaluations of an ECF, of the shape (count, 2).
        b: The evaluations of the other ECF, of the same shape.

    Returns:
        The largest distance of an evaluation of `a` and the one of `b`: 0 for equal
        ECFs and at most 2.

    Raises:
        ValueError: If the shapes are not the same (count, 2).
    """

def test_reproducibility(
    sample: Sample,
    *,
    count: int = 100,
    periods: float = 5.0,
    increment: int = 100,
    tolerance: float = 1e-3,
    max_evaluations: int = 10_000,
    seed: int = 0,
) -> ErrorSample:
    """The test for reproducibility: samples the EFECT error of a sample.

    The sample is divided at random into two halves, and the EFECT error of the halves is
    one evaluation: the largest distance of their ECFs over the transform variable, the
    times and the variables. The evaluations are repeated with new halves until their
    mean no longer changes.

    Args:
        sample: The sample, of two replicates at least.
        count: The number of evaluations of every ECF, two at least.
        periods: The number of periods of the domain of every ECF.
        increment: The number of evaluations of the error between two checks of the
            convergence.
        tolerance: The relative change of the mean of the evaluations below which the
            sampling ends.
        max_evaluations: The largest number of evaluations.
        seed: The seed of the halves.

    Returns:
        The evaluations of the EFECT error with their mean and standard deviation.

    Raises:
        ValueError: For a sample of fewer than two replicates, or options without
            evaluations.
    """

def efect_error(
    reference: Sample, other: Sample, *, count: int = 100, periods: float = 5.0
) -> float:
    """The EFECT error of two samples of the same variables and times.

    The error is the largest distance of the ECFs of the samples over the transform
    variable, the times and the variables. The ECFs of a variable at a time are evaluated
    on the domain of the standard deviation of its values in `reference`.

    Args:
        reference: The sample whose values give the domains of the ECFs.
        other: The sample to compare with it.
        count: The number of evaluations of every ECF.
        periods: The number of periods of the domain of every ECF.

    Returns:
        The EFECT error: 0 for equal samples and at most 2.

    Raises:
        ValueError: If the samples differ in their variables or times, or one is empty.
    """

def halves_error(
    sample: Sample,
    half: Sequence[int] | npt.NDArray[np.integer],
    *,
    count: int = 100,
    periods: float = 5.0,
) -> float:
    """The EFECT error of two halves of one sample: one evaluation of the test for reproducibility.

    The ECFs of a variable at a time are evaluated for both halves on the domain of the
    standard deviation of its values in the whole sample.

    Args:
        sample: The sample, of two replicates at least.
        half: The indices of the replicates of one half, each once and in any order. The
            other half is the rest of the sample.
        count: The number of evaluations of every ECF, two at least.
        periods: The number of periods of the domain of every ECF.

    Returns:
        The EFECT error of the halves.

    Raises:
        ValueError: If the half is no proper subset of the replicates, or the sample or
            the options are not usable.
    """

def p_value(mean: float, stdev: float, error: float, n: int) -> float:
    """The probability that the error of a comparison is drawn from a distribution of errors.

    The probability follows from the inequality of Chebyshev for an unknown mean and
    variance (Saw et al. 1984). It is the `pvals` of libSSR.

    Args:
        mean: The mean of the evaluations of the distribution.
        stdev: The standard deviation of the evaluations (of the sample, with the divisor
            `n - 1`).
        error: The error of the comparison.
        n: The number of evaluations.

    Returns:
        The probability: 1 for an error below the mean.
    """

def compare(
    report: EfectReport,
    sample: Sample,
    *,
    alpha: float = 0.05,
    periods: float = 5.0,
    increment: int = 100,
    tolerance: float = 1e-3,
    max_evaluations: int = 10_000,
    seed: int = 0,
) -> Comparison:
    """The test of a curator: whether an independent sample reproduces a report.

    The first `2 * report.sample_size` replicates of the sample are rounded to the
    significant figures of the report and tested for reproducibility, then a random half
    of them is compared with the report. The report is reproduced when the probability
    that the EFECT error of this comparison is drawn from the distribution of the EFECT
    error of the test is not below the significance level.

    Args:
        report: The report of the modeler.
        sample: The curator's sample, of twice the reported size at least and with the
            variables and the times of the report.
        alpha: The significance level.
        periods: The number of periods of the domain of every ECF of the curator's test
            for reproducibility. The number of evaluations is the one of the report.
        increment: The number of evaluations of the error between two checks of the
            convergence.
        tolerance: The relative change of the mean of the evaluations below which the
            sampling ends.
        max_evaluations: The largest number of evaluations.
        seed: The seed of the halves.

    Returns:
        The EFECT error of the comparison, its probability and the verdict.

    Raises:
        ValueError: If the sample has other variables or times than the report or is too
            small.
    """

def modeler(
    source: Simulator | Callable[[int, int], npt.ArrayLike],
    *,
    variables: list[str] | None = None,
    times: npt.ArrayLike | None = None,
    sample: Sample | None = None,
    threshold: float = 0.075,
    deviations: float = 3.0,
    initial_size: int = 100,
    max_size: int = 100_000,
    growth: float = 2.0,
    sig_figs: int = 6,
    count: int = 100,
    periods: float = 5.0,
    increment: int = 100,
    tolerance: float = 1e-3,
    max_evaluations: int = 10_000,
    seed: int = 0,
    progress: Callable[[SizeTest], object] | None = None,
) -> ModelerOutcome:
    """The workflow of a modeler: grows a sample until it is reproducible and writes its report.

    The sample is tested for reproducibility at increasing sizes. A size is accepted at
    the EFECT convergence point: the mean of the EFECT error plus `deviations` standard
    deviations is below `threshold`. The next size follows from the power law of the error
    over the sizes tested so far. The report holds the ECFs of the first half of the last
    sample.

    Args:
        source: The source of the replicates: a `Simulator`, or a callable
            `(start, stop)` which returns the values of the replicates `start` up to
            `stop` of any simulator as an array of the shape
            (stop - start, times, variables). A source gives the replicate of an index
            the same values in every call.
        variables: The names of the variables of a callable. Not with a `Simulator`,
            which has its own.
        times: The simulation times of a callable. Not with a `Simulator`, which has its
            own.
        sample: The first replicates of the source, if they exist already. The sample is
            not changed.
        threshold: The threshold of the EFECT convergence point.
        deviations: The number of standard deviations of the EFECT convergence point.
        initial_size: The first size of the sample, 4 at least.
        max_size: The largest size of the sample.
        growth: The factor of the next size while no power law predicts one.
        sig_figs: The significant figures the results are rounded to.
        count: The number of evaluations of every ECF, two at least.
        periods: The number of periods of the domain of every ECF.
        increment: The number of evaluations of the error between two checks of the
            convergence.
        tolerance: The relative change of the mean of the evaluations below which the
            sampling of a test ends.
        max_evaluations: The largest number of evaluations of a test.
        seed: The seed of the halves.
        progress: A callable which receives the `SizeTest` of every size after its test.

    Returns:
        The tests of the sizes, the report and the sample of the last size.

    Raises:
        ValueError: If the options are not usable, or the values of the source do not
            fit.
        TypeError: If the source is no `Simulator` and no callable, or a callable comes
            without variables and times.
        RuntimeError: If a replicate of a `Simulator` fails.
    """
