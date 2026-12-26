// The messages of the three kinds of worker. Every request carries an id, which its answer
// repeats.

import type { TimeRange } from "./parts";
import type { Chunk } from "./plan";

/** A failure of a worker: the message of its engine. */
export interface Failure {
  id: number;
  error: string;
}

/** A compiled model: `model.wasm` and the text of `model.json` of sbmlsim-core. */
export interface CompiledModel {
  wasm: Uint8Array;
  description: string;
}

export interface CompileRequest {
  id: number;
  sbml: string;
}
export type CompileAnswer = ({ id: number } & CompiledModel) | Failure;

export type SimRequest =
  | {
      kind: "load";
      id: number;
      model: CompiledModel;
      request: Record<string, unknown>;
      /** The parts of the times the values of a piece are answered in. */
      parts: TimeRange[];
    }
  | ({ kind: "run"; id: number } & Chunk);
/** The values of a piece: for every part of the times, by replicate, time and variable. */
export type SimAnswer = { id: number; values?: Float64Array[] } | Failure;

export interface EfectRequest {
  id: number;
  request: Record<string, unknown>;
  data?: Float64Array;
}
export type EfectAnswer = { id: number; ok: unknown } | Failure;

/** The text of whatever a worker threw. */
export function reason(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
