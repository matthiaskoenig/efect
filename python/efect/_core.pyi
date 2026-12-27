"""The types of the extension module, which is compiled from Rust.

The docstrings are the ones of the module itself (`crates/python/src/lib.rs`): a test
holds the two together.
"""

from collections.abc import Callable, Sequence
from os import PathLike
from typing import Literal, final

import numpy as np
import numpy.typing as npt

from efect._external import ExternalSimulator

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
        """The power law of the statistic over the sizes.

        Of the schedule `"pilot"` it is the law `n**-0.5` through the last test. Of the
        schedule `"doubling"` it is the fit of the sizes tested, with three sizes at least.
        """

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
        threads: The number of threads of the simulations. Without, the threads of
            `set_threads`, which are every CPU by default.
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

def set_threads(threads: int | None = None) -> None:
    """Sets the number of threads of the package.

    The analysis (the tests for reproducibility, the reports and the comparisons) runs on
    as many threads, and a `Simulator` created afterwards without `threads` simulates on as
    many. No result depends on the number.

    Args:
        threads: The number of threads, 1 or more. `None` is every CPU, the default.

    Raises:
        ValueError: For fewer than one thread.
        RuntimeError: If the threads do not start.
    """

def get_threads() -> int:
    """The number of threads of the package: the one of `set_threads`, or the CPUs.

    Returns:
        The number of threads of the analysis, and of a `Simulator` created without
        `threads`.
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

@final
class Edf:
    """An empirical distribution function: ascending values with counts.

    The function of `n` values is `F(x) = #{values <= x} / n`. It is stored as ascending
    knots, each with the number of values above the knot before and up to the knot, so it is
    known exactly at every knot, also with ties. An exact function has every distinct value
    as a knot. A compressed one has the smallest value and the values of evenly spaced
    ranks, and is known between two knots only within the bounds of its values at them.

    Args:
        values: The values, in any order, of the shape (values,).
        knots: The largest number of knots of a compressed function. With 0, or for values
            of no more distinct ones, the function is exact.

    Raises:
        ValueError: Without values, or for a value which is not finite.
    """
    def __new__(cls, values: npt.ArrayLike, knots: int = 0) -> Edf: ...
    def at(self, x: float) -> float:
        """The value of the function.

        Args:
            x: The argument.

        Returns:
            The share of the values which are at most `x`: exact at a knot and for an
            exact function, else the value at the knot below `x`, a lower bound.
        """

    def ks(self, values: npt.ArrayLike) -> tuple[float, float]:
        """The statistic of Kolmogorov and Smirnov against the function of a sample.

        Args:
            values: The values of the sample, in any order, of the shape (values,).

        Returns:
            The largest difference of the two functions as a pair: a lower and an upper
            bound, which are equal for an exact function.

        Raises:
            ValueError: Without values, or for a value which is not finite.
        """

    def energy(self, values: npt.ArrayLike) -> float:
        """The energy distance against the function of a sample.

        Args:
            values: The values of the sample, in any order, of the shape (values,).

        Returns:
            `2 * integral (F - G)^2 dx`, the square of `scipy.stats.energy_distance`. A
            compressed function is taken as linear between its knots.

        Raises:
            ValueError: Without values, or for a value which is not finite.
        """

    @property
    def resolution(self) -> float:
        """The largest uncertainty of the function between two knots, a probability.

        It is 0 for an exact function.
        """
    @property
    def exact(self) -> bool:
        """Whether the knots are all distinct values."""
    @property
    def counts(self) -> npt.NDArray[np.uint64]:
        """The number of values above the knot before and up to each knot, of the shape (knots,)."""
    @property
    def values(self) -> npt.NDArray[np.float64]:
        """The knots, ascending, of the shape (knots,)."""
    @property
    def size(self) -> int:
        """The number of values the function is of."""
    def __eq__(self, other: object) -> bool: ...
    def __len__(self) -> int: ...

@final
class KsReport:
    """A report of the test `ks`: the empirical distribution functions of every cell.

    A cell is a time and a variable. The report of a modeler holds the distribution
    function of every cell of a sample, exactly for a cell of few distinct values and
    compressed to `knots` values else. It is written by `modeler(..., test="ks")` or
    `KsReport.from_sample`, and read by `read_report` or `KsReport.from_json`.
    """
    @staticmethod
    def from_sample(
        sample: Sample,
        *,
        tolerance: float = 0.05,
        alpha: float = 0.05,
        knots: int = 200,
        sig_figs: int = 6,
    ) -> KsReport:
        """The report of a sample.

        Args:
            sample: The sample, as it is: round it before.
            tolerance: The tolerance the report states.
            alpha: The level the report states.
            knots: The largest number of values of a distribution function; 0 stores
                every one exactly.
            sig_figs: The significant figures of the results.

        Returns:
            The report, with the check on the halves of the sample.

        Raises:
            ValueError: For an empty sample, or options which are not usable.
        """

    @staticmethod
    def from_json(text: str) -> KsReport:
        """Reads the JSON text of a report.

        Args:
            text: The JSON text, as `to_json` writes it.

        Returns:
            The report.

        Raises:
            ValueError: For a text which is no JSON of a complete and consistent report.
        """

    @staticmethod
    def read(path: str | PathLike[str]) -> KsReport:
        """Reads the JSON file of a report.

        Args:
            path: The file.

        Returns:
            The report.

        Raises:
            ValueError: For a file which is no JSON of a complete and consistent report.
            OSError: If the file cannot be read.
        """

    def to_json(self) -> str:
        """The JSON text of the report.

        Returns:
            The JSON text. Its doubles are read back to the bit.
        """

    def write(self, path: str | PathLike[str]) -> None:
        """Writes the JSON file of the report.

        Args:
            path: The file.

        Raises:
            OSError: If the file cannot be written.
        """

    def distribution(self, time: int, variable: int) -> Edf:
        """The distribution function of a cell.

        Args:
            time: The index of the time.
            variable: The index of the variable.

        Returns:
            The distribution function.

        Raises:
            ValueError: For an index which is none of the report.
        """

    @property
    def sample_size(self) -> int:
        """The number of replicates the distribution functions are of.

        A curator simulates as many.
        """
    @property
    def version(self) -> int:
        """The version of the format of the report."""
    @property
    def tolerance(self) -> float:
        """The tolerance the sample size follows from."""
    @property
    def test(self) -> str:
        """The test of the report, `"ks"`."""
    @property
    def sig_figs(self) -> int:
        """The significant figures the results were rounded to."""
    @property
    def alpha(self) -> float:
        """The level the sample size follows from."""
    @property
    def knots(self) -> int:
        """The largest number of values of a distribution function, 0 for exact ones."""
    @property
    def simulation_times(self) -> npt.NDArray[np.float64]:
        """The simulation times, of the shape (times,)."""
    @property
    def variable_names(self) -> list[str]:
        """The names of the variables."""
    @property
    def resolution(self) -> float:
        """The largest uncertainty of a compressed distribution function, a probability."""
    @property
    def halves(self) -> dict[str, float | int | str | None]:
        """The check on the halves of the sample.

        A dictionary of the largest statistic of the first half of the replicates against
        the second (`statistic`), its cell (`time`, `variable`) and its adjusted p-value
        (`p_value`); `direction` and `energy` are `None`.
        """
    def __eq__(self, other: object) -> bool: ...

@final
class JointReport:
    """A report of the test `joint`: the distribution functions of projections of replicates.

    A replicate, with all its variables and times, is projected on directions drawn from
    a seed, after every cell is standardized with the mean and the standard deviation of
    calibration replicates. The report holds the distribution function of the projections
    on every direction and what a curator needs to project in the same way. It is written
    by `modeler(..., test="joint")` or `JointReport.from_sample`, and read by `read_report`
    or `JointReport.from_json`.
    """
    @staticmethod
    def from_sample(
        calibration: Sample,
        sample: Sample,
        *,
        tolerance: float = 0.05,
        alpha: float = 0.05,
        knots: int = 200,
        sig_figs: int = 6,
        directions: int = 64,
        seed: int = 0,
    ) -> JointReport:
        """The report of a sample.

        Args:
            calibration: The calibration replicates, which give the constants of the
                standardization. They are other replicates than the ones of `sample`.
            sample: The sample, as it is: round it before.
            tolerance: The tolerance the report states.
            alpha: The level the report states.
            knots: The largest number of values of a distribution function; 0 stores
                every one exactly.
            sig_figs: The significant figures of the results.
            directions: The number of directions.
            seed: The seed of the directions.

        Returns:
            The report, with the check on the halves of the sample.

        Raises:
            ValueError: For samples which do not fit, or options which are not usable.
        """

    @staticmethod
    def from_json(text: str) -> JointReport:
        """Reads the JSON text of a report.

        Args:
            text: The JSON text, as `to_json` writes it.

        Returns:
            The report.

        Raises:
            ValueError: For a text which is no JSON of a complete and consistent report.
        """

    @staticmethod
    def read(path: str | PathLike[str]) -> JointReport:
        """Reads the JSON file of a report.

        Args:
            path: The file.

        Returns:
            The report.

        Raises:
            ValueError: For a file which is no JSON of a complete and consistent report.
            OSError: If the file cannot be read.
        """

    def to_json(self) -> str:
        """The JSON text of the report.

        Returns:
            The JSON text. Its doubles are read back to the bit.
        """

    def write(self, path: str | PathLike[str]) -> None:
        """Writes the JSON file of the report.

        Args:
            path: The file.

        Raises:
            OSError: If the file cannot be written.
        """

    def projection(self, direction: int) -> Edf:
        """The distribution function of the projections on a direction.

        Args:
            direction: The index of the direction.

        Returns:
            The distribution function.

        Raises:
            ValueError: For an index which is none of the report.
        """

    def direction(self, direction: int) -> npt.NDArray[np.float64]:
        """The direction of an index.

        Args:
            direction: The index of the direction.

        Returns:
            The unit vector of the direction, of the shape (dimension,): its coordinates
            are the cells with a variance, in the order of the times and within a time of
            the variables.
        """

    def project(self, sample: Sample) -> npt.NDArray[np.float64]:
        """The projections of the replicates of a sample.

        Args:
            sample: A sample of the variables and the times of the report, as it is.

        Returns:
            The projections, of the shape (directions, replicates).

        Raises:
            ValueError: For a sample of other variables or times.
        """

    @property
    def halves(self) -> dict[str, float | int | str | None]:
        """The check on the halves of the sample.

        A dictionary of the largest statistic of the first half of the replicates against
        the second (`statistic`), its direction (`direction`) or its cell without variance
        (`time`, `variable`), its adjusted p-value (`p_value`) and the energy distance of
        the halves (`energy`).
        """
    @property
    def resolution(self) -> float:
        """The largest uncertainty of a compressed distribution function, a probability."""
    @property
    def test(self) -> str:
        """The test of the report, `"joint"`."""
    @property
    def tolerance(self) -> float:
        """The tolerance the sample size follows from."""
    @property
    def simulation_times(self) -> npt.NDArray[np.float64]:
        """The simulation times, of the shape (times,)."""
    @property
    def knots(self) -> int:
        """The largest number of values of a distribution function, 0 for exact ones."""
    @property
    def variable_names(self) -> list[str]:
        """The names of the variables."""
    @property
    def version(self) -> int:
        """The version of the format of the report."""
    @property
    def means(self) -> npt.NDArray[np.float64]:
        """The mean of every cell in the calibration, of the shape (times, variables)."""
    @property
    def sig_figs(self) -> int:
        """The significant figures the results were rounded to."""
    @property
    def alpha(self) -> float:
        """The level the sample size follows from."""
    @property
    def calibration_size(self) -> int:
        """The number of calibration replicates the constants are of."""
    @property
    def dimension(self) -> int:
        """The dimension of the projection: the number of cells with a variance."""
    @property
    def seed(self) -> int:
        """The seed of the directions."""
    @property
    def directions(self) -> int:
        """The number of directions."""
    @property
    def sample_size(self) -> int:
        """The number of replicates the distribution functions are of.

        A curator simulates as many.
        """
    @property
    def stdevs(self) -> npt.NDArray[np.float64]:
        """The standard deviation of every cell in the calibration, of the shape (times, variables).

        A cell of the standard deviation 0 is not projected and is tested by itself.
        """
    def __eq__(self, other: object) -> bool: ...

@final
class KsComparison:
    """The result of the test of a curator against a report of the test `ks`."""
    @property
    def upper(self) -> float:
        """The largest upper bound of the statistic over the cells."""
    @property
    def adjusted(self) -> npt.NDArray[np.float64]:
        """The adjusted p-value of every cell, of the shape (times, variables)."""
    @property
    def p_values(self) -> npt.NDArray[np.float64]:
        """The p-value of every cell, of the shape (times, variables)."""
    @property
    def sample_size(self) -> int:
        """The sample size of the report and of the curator's sample."""
    @property
    def rejected(self) -> int:
        """The number of cells which are rejected."""
    @property
    def alpha(self) -> float:
        """The significance level."""
    @property
    def p_value(self) -> float:
        """The smallest p-value of the cells, adjusted by the procedure of Holm."""
    @property
    def variable_statistics(self) -> npt.NDArray[np.float64]:
        """The largest statistic of every variable, of the shape (variables,)."""
    @property
    def within_tolerance(self) -> bool:
        """Whether the largest difference is within the tolerance for certain: `upper` is."""
    @property
    def exceeds_tolerance(self) -> bool:
        """Whether the largest difference exceeds the tolerance for certain: `statistic` does.

        Two samples of the model of the reported size do so with the probability of the
        level of the report at most. When neither this nor `within_tolerance` holds, the
        compressed distribution functions of the report do not resolve the tolerance.
        """
    @property
    def statistic(self) -> float:
        """The largest statistic of Kolmogorov and Smirnov over the cells.

        Of a compressed distribution function it is the lower bound, which the p-value is
        of.
        """
    @property
    def variable(self) -> str:
        """The variable of the cell which differs most."""
    @property
    def statistics(self) -> npt.NDArray[np.float64]:
        """The statistic of every cell, of the shape (times, variables)."""
    @property
    def time(self) -> float:
        """The time of the cell which differs most."""
    @property
    def reproduced(self) -> bool:
        """Whether the report is reproduced: no cell is rejected."""
    @property
    def tolerance(self) -> float:
        """The tolerance of the report."""

@final
class JointComparison:
    """The result of the test of a curator against a report of the test `joint`."""
    @property
    def within_tolerance(self) -> bool:
        """Whether the largest difference is within the tolerance for certain: `upper` is."""
    @property
    def exceeds_tolerance(self) -> bool:
        """Whether the largest difference exceeds the tolerance for certain: `statistic` does.

        Two samples of the model of the reported size do so with the probability of the
        level of the report at most. When neither this nor `within_tolerance` holds, the
        compressed distribution functions of the report do not resolve the tolerance.
        """
    @property
    def p_value(self) -> float:
        """The smallest p-value of the hypotheses, adjusted by the procedure of Holm."""
    @property
    def dimension(self) -> int:
        """The dimension of the projection."""
    @property
    def statistic(self) -> float:
        """The largest statistic of Kolmogorov and Smirnov over the hypotheses.

        The hypotheses are the directions and the cells without variance.
        """
    @property
    def energy(self) -> float:
        """The estimate of the energy distance of the standardized replicates.

        It is the mean of the energy distances of the projections times the factor of the
        dimension.
        """
    @property
    def direction(self) -> int | None:
        """The direction which differs most, or `None` if a cell without variance does."""
    @property
    def variable(self) -> str | None:
        """The variable of the cell without variance which differs most, or `None`."""
    @property
    def rejected(self) -> int:
        """The number of hypotheses which are rejected."""
    @property
    def energy_high(self) -> float:
        """The upper end of that interval."""
    @property
    def energy_low(self) -> float:
        """The lower end of the interval which holds the estimate of exact distribution functions."""
    @property
    def energies(self) -> npt.NDArray[np.float64]:
        """The energy distance of the projections of every direction, of the shape (directions,)."""
    @property
    def reproduced(self) -> bool:
        """Whether the report is reproduced: no hypothesis is rejected."""
    @property
    def time(self) -> float | None:
        """The time of the cell without variance which differs most, or `None`."""
    @property
    def tolerance(self) -> float:
        """The tolerance of the report."""
    @property
    def upper(self) -> float:
        """The largest upper bound of the statistic."""
    @property
    def sample_size(self) -> int:
        """The sample size of the report and of the curator's sample."""
    @property
    def statistics(self) -> npt.NDArray[np.float64]:
        """The statistic of every direction, of the shape (directions,)."""
    @property
    def alpha(self) -> float:
        """The significance level."""
    @property
    def adjusted(self) -> npt.NDArray[np.float64]:
        """The adjusted p-value of every direction, of the shape (directions,)."""

@final
class DistributionOutcome:
    """The outcome of the workflow of a modeler with the tests `ks` and `joint`."""
    @property
    def report(self) -> KsReport | JointReport:
        """The report: a `KsReport` or a `JointReport`."""
    @property
    def accepted(self) -> bool:
        """Whether the halves of the sample agree.

        It is the check on the halves of the report: `False` if they differ more than
        halves of independent replicates do at the level of the report.
        """
    @property
    def sample(self) -> Sample:
        """The sample, rounded to the significant figures.

        Of the test `ks` it is the sample of the report. Of the test `joint` it is the
        calibration replicates followed by the sample of the report.
        """

def ks_statistic(a: npt.ArrayLike, b: npt.ArrayLike) -> float:
    """The statistic of Kolmogorov and Smirnov of two samples.

    Args:
        a: The values of one sample, of the shape (values,).
        b: The values of the other sample, of the shape (values,).

    Returns:
        The largest difference of the empirical distribution functions of the samples, as
        `scipy.stats.ks_2samp` gives it.

    Raises:
        ValueError: Without values, or for a value which is not finite.
    """

def ks_p_value(statistic: float, n: int, m: int | None = None) -> float:
    """The p-value of the statistic of Kolmogorov and Smirnov of two samples.

    It is the probability that the statistic of two samples of one continuous distribution
    is `statistic` at least. For samples of one size it is exact (Gnedenko and Korolyuk
    1951). For two sizes it is the limit distribution of Kolmogorov at
    `sqrt(n m / (n + m)) * statistic`. With ties the probability is an upper bound.

    Args:
        statistic: The statistic.
        n: The size of one sample.
        m: The size of the other sample. Without, the size `n`.

    Returns:
        The p-value.
    """

def energy_distance(a: npt.ArrayLike, b: npt.ArrayLike) -> float:
    """The energy distance of two samples of one variable.

    Args:
        a: The values of one sample, of the shape (values,).
        b: The values of the other sample, of the shape (values,).

    Returns:
        `2 E|X - Y| - E|X - X'| - E|Y - Y'|`, which is `2 * integral (F - G)^2 dx` of the
        empirical distribution functions: the square of `scipy.stats.energy_distance`.

    Raises:
        ValueError: Without values, or for a value which is not finite.
    """

def holm(p_values: npt.ArrayLike) -> npt.NDArray[np.float64]:
    """The p-values adjusted by the procedure of Holm.

    The hypotheses whose adjusted p-value is below a level are rejected with the
    family-wise error rate of that level, whatever the dependence of the tests.

    Args:
        p_values: The p-values, of the shape (hypotheses,).

    Returns:
        The adjusted p-values in the order of `p_values`, of the shape (hypotheses,).
    """

def sample_size(hypotheses: int, tolerance: float = 0.05, alpha: float = 0.05) -> int:
    """The sample size of a tolerance of distribution functions.

    At this size the statistics of Kolmogorov and Smirnov of `hypotheses` cells or
    directions of two independent samples of one distribution are all at most `tolerance`
    with the probability `1 - alpha` at least:
    `max(458, ceil(ln(2 * hypotheses / alpha) / tolerance**2))`, made even.

    Args:
        hypotheses: The number of distribution functions which are compared.
        tolerance: The largest difference of two distribution functions, a probability.
        alpha: The probability with which two samples may exceed the tolerance.

    Returns:
        The sample size.

    Raises:
        ValueError: Without a hypothesis, or for a tolerance or a level outside of 0 to 1.
    """

def compare_samples(
    a: Sample,
    b: Sample,
    *,
    test: Literal["ks", "joint"] = "ks",
    directions: int = 64,
    seed: int = 0,
) -> dict[str, float | int | str | npt.NDArray[np.float64]]:
    """Compares two samples of the same variables and times by the test `ks` or `joint`.

    With the test `ks` every cell is compared by the statistic of Kolmogorov and Smirnov.
    With the test `joint` the replicates are standardized with the mean and the standard
    deviation of the pooled sample and projected on directions, and every direction is
    compared. The p-values are adjusted by the procedure of Holm.

    Args:
        a: One sample.
        b: The other sample.
        test: `"ks"` or `"joint"`.
        directions: The number of directions of the test `joint`.
        seed: The seed of the directions of the test `joint`.

    Returns:
        A dictionary of the largest statistic (`statistic`), the smallest adjusted
        p-value (`p_value`) and how the p-values were computed (`p_value_method`:
        `"exact"` for samples of one size, `"asymptotic"` else). The test `ks` adds the
        cell of the largest difference (`time`, `variable`) and the statistic of every
        cell (`statistics`, of the shape (times, variables)). The test `joint` adds the
        direction of the largest statistic (`direction`), the estimate of the energy
        distance (`energy`), the dimension (`dimension`) and the statistic of every
        direction (`statistics`, of the shape (directions,)).

    Raises:
        ValueError: If the samples differ in their variables or times, one is empty, or
            the test is not known.
    """

def read_report(path: str | PathLike[str]) -> EfectReport | KsReport | JointReport:
    """Reads the JSON file of a report of any test.

    Args:
        path: The file.

    Returns:
        An `EfectReport`, a `KsReport` or a `JointReport`: a report names its test in its
        field `test`, and a report without it is the EFECT report of libSSR.

    Raises:
        ValueError: For a file which is no JSON of a complete and consistent report.
        OSError: If the file cannot be read.
    """

def compare(
    report: EfectReport | KsReport | JointReport,
    sample: Sample,
    *,
    alpha: float = 0.05,
    periods: float = 5.0,
    increment: int = 100,
    tolerance: float = 1e-3,
    max_evaluations: int = 10_000,
    seed: int = 0,
) -> Comparison | KsComparison | JointComparison:
    """The test of a curator: whether an independent sample reproduces a report.

    The test is the one of the report.

    For an `EfectReport` the first `2 * report.sample_size` replicates of the sample are
    rounded to the significant figures of the report and tested for reproducibility, then
    a random half of them is compared with the report. The report is reproduced when the
    probability that the EFECT error of this comparison is drawn from the distribution of
    the EFECT error of the test is not below the significance level.

    For a `KsReport` the first `report.sample_size` replicates are rounded and the
    distribution function of every cell is compared with the reported one by the statistic
    of Kolmogorov and Smirnov. For a `JointReport` the replicates are projected on the
    directions of the report and the distribution functions of the projections are
    compared. In both the exact p-values are adjusted by the procedure of Holm, and the
    report is reproduced when no adjusted p-value is below the significance level.

    Args:
        report: The report of the modeler.
        sample: The curator's sample, with the variables and the times of the report: of
            twice the reported size at least for an `EfectReport`, of the reported size at
            least for a `KsReport` or a `JointReport`.
        alpha: The significance level.
        periods: The number of periods of the domain of every ECF of the curator's test
            for reproducibility. The number of evaluations is the one of the report. Of an
            `EfectReport` only, as the four options which follow.
        increment: The number of evaluations of the error between two checks of the
            convergence.
        tolerance: The relative change of the mean of the evaluations below which the
            sampling ends.
        max_evaluations: The largest number of evaluations.
        seed: The seed of the halves.

    Returns:
        The result of the test of the report: a `Comparison`, a `KsComparison` or a
        `JointComparison`, each with the p-value and the verdict `reproduced`.

    Raises:
        ValueError: If the sample has other variables or times than the report or is too
            small.
        TypeError: If the report is no report.
    """

def modeler(
    source: Simulator | ExternalSimulator | Callable[[int, int], npt.ArrayLike],
    *,
    variables: list[str] | None = None,
    times: npt.ArrayLike | None = None,
    sample: Sample | None = None,
    test: Literal["efect", "ks", "joint"] = "efect",
    threshold: float = 0.075,
    deviations: float = 3.0,
    schedule: Literal["pilot", "doubling"] = "pilot",
    pilot_size: int = 1000,
    margin: float = 1.06,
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
    ks_tolerance: float = 0.05,
    alpha: float = 0.05,
    knots: int = 200,
    directions: int = 64,
    calibration: int = 1000,
    projection_seed: int = 0,
    progress: Callable[[SizeTest], object] | None = None,
) -> ModelerOutcome | DistributionOutcome:
    """The workflow of a modeler: simulates a reproducible sample and writes its report.

    `test` chooses how samples are compared.

    With `"efect"` the sample is tested for reproducibility at increasing sizes. A size is
    accepted at the EFECT convergence point: the mean of the EFECT error plus `deviations`
    standard deviations is below `threshold`. The sizes follow `schedule`: `"pilot"` tests
    a pilot sample of `pilot_size` replicates, predicts the size from the statistic of that
    test, which falls as the inverse square root of the size, and confirms it with one
    test; `"doubling"` doubles `initial_size` and then fits a power law to the sizes tested
    so far. The report holds the ECFs of the first half of the last sample.

    With `"ks"` the sample has the size at which two independent samples differ by at most
    `ks_tolerance` in the distribution function of every cell with the probability
    `1 - alpha` at least (`sample_size`), and the report holds the distribution function of
    every cell. With `"joint"` the first `calibration` replicates give the mean and the
    standard deviation of every cell, and the report holds the distribution functions of
    the projections of the replicates after them on `directions` directions.

    Args:
        source: The source of the replicates: a `Simulator`, an `ExternalSimulator`,
            or a callable `(start, stop)` which returns the values of the replicates
            `start` up to `stop` of any simulator as an array of the shape
            (stop - start, times, variables). A source gives the replicate of an index
            the same values in every call.
        variables: The names of the variables of a callable. Not with a simulator, which
            has its own.
        times: The simulation times of a callable. Not with a simulator, which has its
            own.
        sample: The first replicates of the source, if they exist already. The sample is
            not changed.
        test: `"efect"`, `"ks"` or `"joint"`.
        threshold: The threshold of the EFECT convergence point.
        deviations: The number of standard deviations of the EFECT convergence point.
        schedule: `"pilot"` or `"doubling"`, of the test `"efect"`.
        pilot_size: The size of the pilot sample of the schedule `"pilot"`, 4 at least.
        margin: The factor of the size the schedule `"pilot"` predicts, 1 at least: the
            scatter of the statistic between two tests.
        initial_size: The first size of the sample of the schedule `"doubling"`, 4 at
            least.
        max_size: The largest size of the sample of the test `"efect"`.
        growth: The factor of the next size of the schedule `"doubling"` while no power
            law predicts one.
        sig_figs: The significant figures the results are rounded to.
        count: The number of evaluations of every ECF, two at least.
        periods: The number of periods of the domain of every ECF.
        increment: The number of evaluations of the error between two checks of the
            convergence.
        tolerance: The relative change of the mean of the evaluations below which the
            sampling of a test ends.
        max_evaluations: The largest number of evaluations of a test.
        seed: The seed of the halves.
        ks_tolerance: The tolerance of the tests `"ks"` and `"joint"`: the largest
            difference of two distribution functions, a probability.
        alpha: The level of the tests `"ks"` and `"joint"`: the probability with which
            two samples of the model may differ by more than the tolerance.
        knots: The largest number of values of a distribution function of a report; 0
            stores every one exactly.
        directions: The number of directions of the test `"joint"`.
        calibration: The number of calibration replicates of the test `"joint"`.
        projection_seed: The seed of the directions of the test `"joint"`.
        progress: A callable which receives the `SizeTest` of every size after its test,
            of the test `"efect"`.

    Returns:
        Of the test `"efect"` a `ModelerOutcome`: the tests of the sizes, the report and
        the sample of the last size. Of the tests `"ks"` and `"joint"` a
        `DistributionOutcome`: the report and the sample.

    Raises:
        ValueError: If the options are not usable, or the values of the source do not
            fit.
        TypeError: If the source is no simulator and no callable, a simulator comes
            with variables or times, or a callable without them.
        RuntimeError: If a replicate of a `Simulator` fails.
    """
