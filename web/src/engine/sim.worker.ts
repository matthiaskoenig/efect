// A worker of the pool: one engine of sbmlsim-core with one model and one prepared request.
//
// A static host sends no COOP or COEP headers, so there is no shared memory and the engine is
// not threaded. Parallelism is several workers, each with its own instance. The replicate `i`
// is the point `i` of the request, so the values do not depend on the worker which simulates
// it.

import { type Instance, type PreparedSimulation, createRuntime } from "sbmlsim-core";
import engineUrl from "sbmlsim-core/runtime/engine.wasm?url";
import mathlibUrl from "sbmlsim-core/runtime/mathlib.wasm?url";

import { type SimAnswer, type SimRequest, reason } from "./messages";
import type { TimeRange } from "./parts";

let instance: Instance | undefined;
let plan: PreparedSimulation | undefined;
/** The number of selections of the request, the time included. */
let columns = 0;
let rows = 0;
let parts: TimeRange[] = [];

async function bytes(url: string): Promise<ArrayBuffer> {
  const answer = await fetch(new URL(url, self.location.href));
  if (!answer.ok) {
    throw new Error(`The engine did not load (${answer.status}).`);
  }
  return answer.arrayBuffer();
}

/**
 * The values of the replicates of a piece, without the time: for every part of the times an
 * array by replicate, time and variable, which the worker of the analysis of that part gets.
 */
function run(first: number, count: number): Float64Array[] {
  if (instance === undefined || plan === undefined) {
    throw new Error("no model is loaded");
  }
  const variables = columns - 1;
  const values = parts.map((part) => new Float64Array(count * (part.to - part.from) * variables));
  for (let i = 0; i < count; i++) {
    const table = instance.simulatePrepared(plan, [], first + i);
    if (table.nRows !== rows || table.values.length !== rows * columns) {
      throw new Error(`${table.nRows} rows for ${rows} simulation times`);
    }
    parts.forEach((part, index) => {
      const out = values[index]!;
      let at = i * (part.to - part.from) * variables;
      for (let row = part.from; row < part.to; row++) {
        for (let column = 1; column < columns; column++) {
          out[at++] = table.values[row * columns + column]!;
        }
      }
    });
  }
  return values;
}

self.onmessage = async (event: MessageEvent<SimRequest>) => {
  const message = event.data;
  const { id } = message;
  try {
    if (message.kind === "load") {
      const [engine, mathlib] = await Promise.all([bytes(engineUrl), bytes(mathlibUrl)]);
      const runtime = await createRuntime({ engine, mathlib });
      instance = await runtime.instantiate(message.model.wasm, message.model.description);
      plan = instance.prepare(message.request);
      columns = (message.request.selections as string[]).length;
      rows = (message.request.output as { times: number[] }).times.length;
      parts = message.parts;
      const answer: SimAnswer = { id };
      self.postMessage(answer);
      return;
    }
    const values = run(message.first, message.count);
    const answer: SimAnswer = { id, values };
    self.postMessage(answer, { transfer: values.map((part) => part.buffer) });
  } catch (error) {
    const answer: SimAnswer = { id, error: reason(error) };
    self.postMessage(answer);
  }
};
