// What the page reads from the description of a compiled model (`model.json` of
// sbmlsim-core).

import type { Method } from "../engine/request";

/** A value of a model which changes over time and can be a variable of a sample. */
export interface ModelVariable {
  id: string;
  species: boolean;
}

export interface ModelInfo {
  id: string;
  /** The states of the model: its species and the other values with a rate. */
  variables: ModelVariable[];
  /** Whether the model has reactions the method of Gillespie fires. */
  reactions: boolean;
  /** Why the method of Gillespie does not simulate the model, by the compiler. */
  refused: string[];
  timeUnit: string;
}

/** The most variables chosen by default: every further one makes every test slower. */
const MOST_DEFAULT = 6;

export function describeModel(description: string): ModelInfo {
  const parsed = JSON.parse(description) as {
    id?: string;
    states?: { id: string; kind?: unknown }[];
    stochastic?: { reactions?: unknown[]; refused?: unknown[] };
    time_unit?: string;
  };
  const refused = (parsed.stochastic?.refused ?? []).map((entry) =>
    typeof entry === "string" ? entry : JSON.stringify(entry),
  );
  return {
    id: parsed.id ?? "model",
    variables: (parsed.states ?? []).map((state) => ({
      id: state.id,
      species: typeof state.kind === "object" && state.kind !== null && "species" in state.kind,
    })),
    reactions: (parsed.stochastic?.reactions ?? []).length > 0,
    refused,
    timeUnit: parsed.time_unit ?? "",
  };
}

/** The variables chosen for a model nobody chose variables for: its first species. */
export function defaultVariables(info: ModelInfo): string[] {
  const species = info.variables.filter((variable) => variable.species);
  const from = species.length > 0 ? species : info.variables;
  return from.slice(0, MOST_DEFAULT).map((variable) => variable.id);
}

/** The method a model is simulated with unless somebody says otherwise. */
export function defaultMethod(info: ModelInfo): Method {
  return info.reactions && info.refused.length === 0 ? "gillespie" : "deterministic";
}
