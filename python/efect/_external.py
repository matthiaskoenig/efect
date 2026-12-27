"""An external simulator: replicates of any generator in Python as a source of samples."""

from __future__ import annotations

import threading
import time
from collections.abc import Callable
from typing import Any, Self

import numpy as np
import numpy.typing as npt

from efect._core import DistributionOutcome, ModelerOutcome, Sample, modeler

__all__ = ["ExternalSimulator"]


#: The options of a `Simulator` which describe an SBML model and its simulation.
_SIMULATOR_OPTIONS = (
    "method",
    "threads",
    "values",
    "negative_propensity",
    "system_size",
)


def _no_options(options: dict[str, Any]) -> None:
    """Raises the error of options which an external simulator does not have."""
    if not options:
        return
    name = next(iter(options))
    if name in _SIMULATOR_OPTIONS:
        raise TypeError(
            f"an ExternalSimulator has no option `{name}`: it is an option of a "
            "Simulator of an SBML model. The generator sets the method, the values of "
            "the model and the threads of an external simulator"
        )
    raise TypeError(
        f"an ExternalSimulator has no option `{name}`: its options are `variables`, "
        "`times`, `seed` and `block`"
    )


class ExternalSimulator:
    """A simulator of the replicates of a generator in Python.

    The generator is any code which draws replicates: a stochastic differential
    equation, an agent-based model, a wrapper of another tool. The simulator gives it
    the random numbers, and it is used as a `Simulator` of an SBML model is:
    `efect.modeler(simulator)` runs the workflow of a modeler and `simulator.sample`
    gives the sample of a curator for `compare` and `compare_samples`.

    The replicates are generated in blocks of `block` replicates: the block `k` holds
    the replicates `k * block` up to `(k + 1) * block`. For a block the generator is
    called once, with a `numpy.random.Generator` of the seed sequence
    `numpy.random.SeedSequence(seed, spawn_key=(k,))` and the size `block`. So the
    replicate of an index has the same values in every call, whatever the replicates
    requested before it and however a request is split, and the blocks and the seeds
    are independent streams of random numbers. The replicates depend on `seed`, on
    `block` and on the order in which the generator draws.

    An engine which has a stream of random numbers of its own for every replicate takes
    the index of the first replicate and the seed in place of `rng`:
    `ExternalSimulator.indexed`.

    Args:
        generate: The generator `(rng, size)`: it returns `size` replicates as an array
            of the shape (size, times, variables) and draws every random number from
            `rng`. A tool which takes a seed gets one from `rng.integers`.
        variables: The names of the variables, each once.
        times: The simulation times.
        seed: The seed of the replicates, not negative.
        block: The number of replicates of one call of the generator. With 1 the
            generator simulates one replicate per call, each with its own stream.
        **unsupported: No further option exists: one is refused, an option of a
            `Simulator` with its reason.

    Raises:
        TypeError: If `generate` is not callable, or with another option, such as
            `method` or `system_size` of a `Simulator`.
        ValueError: Without variables or times, with a repeated variable, a time which
            is not finite, a negative seed or a block below 1.
    """

    def __init__(
        self,
        generate: Callable[[np.random.Generator, int], npt.ArrayLike],
        *,
        variables: list[str],
        times: npt.ArrayLike,
        seed: int = 0,
        block: int = 1000,
        **unsupported: Any,
    ) -> None:
        if not callable(generate):
            raise TypeError("the generator is a callable (rng, size)")
        _no_options(unsupported)
        # a sample checks the variables and the times as every sample does
        empty = Sample(list(variables), times)
        if seed < 0:
            raise ValueError(f"the seed {seed} is negative")
        if block < 1:
            raise ValueError(f"the block of {block} replicates is below 1")
        self._generate: Callable[..., npt.ArrayLike] = generate
        self._indexed = False
        self._variables: list[str] = empty.variables
        self._times: npt.NDArray[np.float64] = empty.times
        self._seed = int(seed)
        self._block = int(block)
        self._lock = threading.Lock()
        # the block generated last: the schedules request the replicates in steps, and
        # the next step starts in the block where the one before ended
        self._cached: tuple[int, npt.NDArray[np.float64]] | None = None
        self._generated = 0
        self._seconds = 0.0

    @classmethod
    def indexed(
        cls,
        generate: Callable[[int, int, int], npt.ArrayLike],
        *,
        variables: list[str],
        times: npt.ArrayLike,
        seed: int = 0,
        block: int = 1000,
        **unsupported: Any,
    ) -> Self:
        """A simulator of a generator which is given replicates by their index.

        It is for an engine with a stream of random numbers of its own per replicate,
        which needs no `numpy.random.Generator`. The generator is called once per block
        as `generate(first, size, seed)`, with the index `first` of the first replicate
        of the block, the size `block` and the seed of the simulator. The generator
        gives the replicate of an index and a seed the same values in every call,
        whatever `first` and `size` are: then the replicates do not depend on the
        requests and not on `block`.

        Args:
            generate: The generator `(first, size, seed)`: it returns the replicates
                `first` up to `first + size` of the seed as an array of the shape
                (size, times, variables). The three arguments are passed by position.
            variables: The names of the variables, each once.
            times: The simulation times.
            seed: The seed of the replicates, not negative.
            block: The number of replicates of one call of the generator.
            **unsupported: No further option exists: one is refused, an option of a
                `Simulator` with its reason.

        Returns:
            The simulator.

        Raises:
            TypeError: If `generate` is not callable, or with another option, such as
            `method` or `system_size` of a `Simulator`.
            ValueError: Without variables or times, with a repeated variable, a time
                which is not finite, a negative seed or a block below 1.
        """
        if not callable(generate):
            raise TypeError("the generator is a callable (first, size, seed)")
        _no_options(unsupported)
        simulator = cls(
            generate,  # type: ignore[arg-type]
            variables=variables,
            times=times,
            seed=seed,
            block=block,
        )
        simulator._indexed = True
        return simulator

    def __repr__(self) -> str:
        """The simulator with the number of its times and its variables."""
        return (
            f"ExternalSimulator(times={len(self._times)}, variables={self._variables})"
        )

    @property
    def variables(self) -> list[str]:
        """The variables of the replicates."""
        return list(self._variables)

    @property
    def times(self) -> npt.NDArray[np.float64]:
        """The simulation times of the replicates, of the shape (times,)."""
        return self._times.copy()

    @property
    def seed(self) -> int:
        """The seed of the replicates."""
        return self._seed

    @property
    def block(self) -> int:
        """The number of replicates of one call of the generator."""
        return self._block

    @property
    def throughput(self) -> dict[str, float | int | None]:
        """The work and the time of the generator so far, measured around its calls.

        The keys are `replicates` (the ones generated, in whole blocks), `values` (one
        per replicate, time and variable), `simulation_seconds` and
        `replicates_per_second`, which is `None` before a simulation.
        """
        with self._lock:
            generated, seconds = self._generated, self._seconds
        return {
            "replicates": generated,
            "values": generated * len(self._times) * len(self._variables),
            "simulation_seconds": seconds,
            "replicates_per_second": generated / seconds if seconds > 0.0 else None,
        }

    def _values(self, block: int) -> npt.NDArray[np.float64]:
        """The checked values of a block, of the shape (block, times, variables)."""
        if self._cached is not None and self._cached[0] == block:
            return self._cached[1]
        started = time.perf_counter()
        if self._indexed:
            result = self._generate(block * self._block, self._block, self._seed)
        else:
            sequence = np.random.SeedSequence(self._seed, spawn_key=(block,))
            result = self._generate(np.random.default_rng(sequence), self._block)
        seconds = time.perf_counter() - started
        values = self._checked(result, block * self._block)
        self._cached = (block, values)
        self._generated += self._block
        self._seconds += seconds
        return values

    def _checked(self, result: Any, first: int) -> npt.NDArray[np.float64]:
        """The values of a call of the generator as doubles, or the error of the call."""
        try:
            array = np.asarray(result)
        except ValueError as error:  # rows of different lengths
            raise ValueError(f"the generator returned no array: {error}") from error
        kind = array.dtype.kind
        if kind not in "biuf":
            raise ValueError(
                f"the generator returned values of the type {array.dtype}, "
                "expected real numbers"
            )
        expected = (self._block, len(self._times), len(self._variables))
        if array.shape != expected:
            raise ValueError(
                f"the generator returned the shape {array.shape}, expected {expected}: "
                f"{self._block} replicates, {len(self._times)} times and "
                f"{len(self._variables)} variables"
            )
        values = np.ascontiguousarray(array, dtype=np.float64)
        finite = np.isfinite(values)
        if not finite.all():
            replicate, at, variable = (int(i) for i in np.argwhere(~finite)[0])
            raise ValueError(
                f"the generator returned the value {values[replicate, at, variable]} "
                f"of the variable {self._variables[variable]} at the time "
                f"{self._times[at]} in the replicate {first + replicate}"
            )
        return values

    def replicates(self, start: int, stop: int) -> npt.NDArray[np.float64]:
        """Simulates replicates.

        Args:
            start: The index of the first replicate.
            stop: The index after the last replicate.

        Returns:
            The values of the replicates `start` up to `stop`, of the shape
            (stop - start, times, variables), in a new array.

        Raises:
            ValueError: If `start` is negative or `stop` is below `start`, or the
                generator returns values which are not real numbers, not finite or
                not of the shape (block, times, variables).
        """
        if start < 0 or stop < start:
            raise ValueError(f"the replicates {start} up to {stop} are no range")
        size = self._block
        values = np.empty((stop - start, len(self._times), len(self._variables)))
        with self._lock:
            for block in range(start // size, -(-stop // size)):
                first = block * size
                low, high = max(start, first), min(stop, first + size)
                values[low - start : high - start] = self._values(block)[
                    low - first : high - first
                ]
        return values

    def sample(self, size: int) -> Sample:
        """Simulates the sample of the first replicates.

        Args:
            size: The number of replicates.

        Returns:
            The sample of the replicates 0 up to `size`.

        Raises:
            ValueError: If the size is negative, or the values of the generator do not
                fit.
        """
        return Sample.from_array(self.replicates(0, size), self._variables, self._times)

    def modeler(self, **options: Any) -> ModelerOutcome | DistributionOutcome:
        """The workflow of a modeler on the replicates of the simulator.

        It is `efect.modeler(simulator, **options)`.

        Args:
            **options: The options of `efect.modeler` after `variables` and `times`,
                e.g. `test`, `schedule`, `threshold` and `progress`.

        Returns:
            Of the test `"efect"` a `ModelerOutcome`, of the tests `"ks"` and `"joint"`
            a `DistributionOutcome`.

        Raises:
            ValueError: If the options are not usable, or the values of the generator
                do not fit.
        """
        return modeler(self, **options)
