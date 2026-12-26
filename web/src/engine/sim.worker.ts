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

let instance: Instance | undefined;
let plan: PreparedSimulation | undefined;
/** The number of selections of the request, the time included. */
let columns = 0;
let rows = 0;

async function bytes(url: string): Promise<ArrayBuffer> {
  const answer = await fetch(new URL(url, self.location.href));
  if (!answer.ok) {
    throw new Error(`The engine did not load (${answer.status}).`);
  }
  return answer.arrayBuffer();
}

/** The values of the replicates of a piece: by replicate, time and variable, without the time. */
function run(first: number, count: number): Float64Array {
  if (instance === undefined || plan === undefined) {
    throw new Error("no model is loaded");
  }
  const variables = columns - 1;
  const values = new Float64Array(count * rows * variables);
  let at = 0;
  for (let i = 0; i < count; i++) {
    const table = instance.simulatePrepared(plan, [], first + i);
    if (table.nRows !== rows || table.values.length !== rows * columns) {
      throw new Error(`${table.nRows} rows for ${rows} simulation times`);
    }
    for (let row = 0; row < rows; row++) {
      for (let column = 1; column < columns; column++) {
        values[at++] = table.values[row * columns + column]!;
      }
    }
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
      const answer: SimAnswer = { id };
      self.postMessage(answer);
      return;
    }
    const values = run(message.first, message.count);
    const answer: SimAnswer = { id, values };
    self.postMessage(answer, { transfer: [values.buffer] });
  } catch (error) {
    const answer: SimAnswer = { id, error: reason(error) };
    self.postMessage(answer);
  }
};
