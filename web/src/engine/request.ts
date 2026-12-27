// The request of the replicates: one prepared request of sbmlsim-core, whose point `i` is the
// replicate `i`. It is the request of the simulator of the efect crate (`crates/sim`), so a
// page, the command line and the python package simulate the same replicates of a seed.

/** How the replicates differ: by the firings of the reactions, or by the draws of distrib. */
export type Method = "gillespie" | "deterministic";

/**
 * What a negative kinetic law does with the method of Gillespie: it ends the run with an
 * error, or the reaction fires in its reverse direction with the absolute value of the law as
 * its propensity (`negative_propensity` of sbmlsim-core).
 */
export type NegativePropensity = "error" | "reverse";

/**
 * The system size of the method of Gillespie (`system_size` of sbmlsim-core): the particles
 * which one unit of the amounts of the model stands for, a positive number, or `null` for the
 * model as it is written, whose amounts are the particles.
 */
export type SystemSize = number | null;

/** What a modeler or a curator simulates. */
export interface Setup {
  method: Method;
  /** With the method of Gillespie; the deterministic method ignores it. */
  negativePropensity: NegativePropensity;
  /** With the method of Gillespie; the deterministic method ignores it. */
  systemSize: SystemSize;
  /** The selections of sbmlsim-core: the id of a species, a parameter or a compartment. */
  variables: string[];
  /** The simulation times, ascending from 0. */
  times: number[];
  seed: number;
}

/** `steps + 1` evenly spaced times from 0 to `end`, as `uniform_times` of `crates/sim`. */
export function uniformTimes(end: number, steps: number): number[] {
  if (!Number.isFinite(end) || end <= 0) {
    throw new Error("The simulation end is a positive number.");
  }
  if (!Number.isInteger(steps) || steps < 1) {
    throw new Error("The number of steps is a positive whole number.");
  }
  return Array.from({ length: steps + 1 }, (_, i) => (end * i) / steps);
}

/** Whether a system size is one: not set, or a positive and finite number. */
export function isSystemSize(value: unknown): value is SystemSize {
  return value === null || (typeof value === "number" && Number.isFinite(value) && value > 0);
}

/** The reason a setup cannot be simulated, or `null`. */
export function setupProblem(setup: Setup): string | null {
  if (setup.method === "gillespie" && !isSystemSize(setup.systemSize)) {
    return "The system size is a positive number, or empty.";
  }
  if (setup.variables.length === 0) {
    return "Choose at least one variable.";
  }
  if (new Set(setup.variables).size !== setup.variables.length) {
    return "A variable is chosen twice.";
  }
  const { times } = setup;
  if (times.length < 2 || times[0] !== 0 || times.some((t, i) => i > 0 && !(t > times[i - 1]!))) {
    return "The simulation times ascend from 0.";
  }
  if (!Number.isSafeInteger(setup.seed) || setup.seed < 0) {
    return "The seed is a whole number, 0 or larger.";
  }
  return null;
}

/** The settings of the integrator, the defaults of sbmlsim-core. */
const SETTINGS = {
  relative_tolerance: 1e-6,
  absolute_tolerance: { scalar: 1e-12 },
  maximum_num_steps: 20000,
  maximum_time_step: 0,
  initial_time_step: 0,
  stiff: true,
  linear_solver: "auto",
  jacobian: "auto",
};

/** Whether a request is a stochastic simulation: the method of Gillespie. */
export function isStochastic(request: Record<string, unknown>): boolean {
  return (request.settings as { method?: string } | undefined)?.method === "gillespie";
}

/**
 * The settings of a setup: the method, and the negative propensity and the system size only
 * where they are set, so a request without them is the one it was before.
 */
function settings(setup: Setup): Record<string, unknown> {
  if (setup.method !== "gillespie") {
    return SETTINGS;
  }
  return {
    ...SETTINGS,
    method: "gillespie",
    ...(setup.negativePropensity === "reverse" ? { negative_propensity: "reverse" } : {}),
    ...(setup.systemSize === null ? {} : { system_size: setup.systemSize }),
  };
}

/** The simulation request of a setup (`SimulationRequest` of sbmlsim-core). */
export function buildRequest(setup: Setup): Record<string, unknown> {
  const problem = setupProblem(setup);
  if (problem !== null) {
    throw new Error(problem);
  }
  return {
    contract: "simulation/1",
    start: 0,
    end: setup.times[setup.times.length - 1],
    output: { times: setup.times },
    preinit: [],
    changes: [],
    steady_state: null,
    selections: ["time", ...setup.variables],
    settings: settings(setup),
    seed: setup.seed,
  };
}
