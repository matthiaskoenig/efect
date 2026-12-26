import { describe, expect, it } from "vitest";

import type { SimRequest } from "../../src/engine/messages";
import { SimPool } from "../../src/engine/pool";
import { buildRequest } from "../../src/engine/request";
import { Cancelled, EngineFailure, type WorkerLike } from "../../src/engine/rpc";
import { reportedEcf } from "../../src/engine/session";

const request = buildRequest({ method: "gillespie", variables: ["X"], times: [0, 1], seed: 0 });
const model = { wasm: new Uint8Array(), description: "{}" };

/**
 * A worker whose replicate `i` has the values `i` and `i + 0.5`, answered after a delay of
 * its own, so the answers of a pool arrive out of order.
 */
class FakeWorker implements WorkerLike {
  onmessage: ((event: MessageEvent) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  terminated = false;
  runs = 0;

  constructor(
    private readonly delay: number,
    private readonly refuse: string | null = null,
  ) {}

  postMessage(message: SimRequest): void {
    setTimeout(() => {
      if (this.terminated) {
        return;
      }
      let answer: object = { id: message.id };
      if (message.kind === "load" && this.refuse !== null) {
        answer = { id: message.id, error: this.refuse };
      } else if (message.kind === "run") {
        this.runs++;
        const values = new Float64Array(message.count * 2);
        for (let i = 0; i < message.count; i++) {
          values[2 * i] = message.first + i;
          values[2 * i + 1] = message.first + i + 0.5;
        }
        answer = { id: message.id, values };
      }
      this.onmessage?.({ data: answer } as MessageEvent);
    }, this.delay);
  }

  terminate(): void {
    this.terminated = true;
  }
}

function pool(
  size: number,
  refuse: string | null = null,
): { pool: SimPool; workers: FakeWorker[] } {
  const workers: FakeWorker[] = [];
  const made = new SimPool(() => {
    const worker = new FakeWorker(3 - (workers.length % 3), refuse);
    workers.push(worker);
    return worker;
  }, size);
  return { pool: made, workers };
}

describe("SimPool", () => {
  it("gives the replicates in order, whatever the number of workers", async () => {
    const results: number[][] = [];
    for (const size of [1, 3, 5]) {
      const made = pool(size);
      await made.pool.load(model, request);
      results.push(Array.from(await made.pool.simulate(10, 1000)));
      expect(made.workers).toHaveLength(size);
    }
    expect(results[0]!.slice(0, 4)).toEqual([10, 10.5, 11, 11.5]);
    expect(results[0]).toHaveLength(2000);
    expect(results[1]).toEqual(results[0]);
    expect(results[2]).toEqual(results[0]);
  });

  it("shares the pieces between its workers and reports the progress", async () => {
    const made = pool(4);
    await made.pool.load(model, request);
    const seen: number[] = [];
    await made.pool.simulate(0, 4000, (done) => seen.push(done));
    expect(seen.at(-1)).toBe(4000);
    expect([...seen].sort((a, b) => a - b)).toEqual(seen);
    expect(made.workers.every((worker) => worker.runs > 0)).toBe(true);
  });

  it("fails with the reason of the engine for a model it refuses", async () => {
    const made = pool(3, "the method gillespie does not simulate a model with events");
    const failure = await made.pool.load(model, request).catch((error: unknown) => error);
    expect(failure).toBeInstanceOf(EngineFailure);
    expect((failure as Error).message).toMatch(/events/);
  });

  it("fails as cancelled when it is terminated", async () => {
    const made = pool(2);
    await made.pool.load(model, request);
    const running = made.pool.simulate(0, 5000);
    made.pool.terminate();
    await expect(running).rejects.toBeInstanceOf(Cancelled);
    expect(made.workers.every((worker) => worker.terminated)).toBe(true);
    await expect(made.pool.simulate(0, 10)).rejects.toBeInstanceOf(Cancelled);
  });
});

describe("reportedEcf", () => {
  const report = {
    level: 0,
    version: 0,
    variableNames: ["X"],
    simulationTimes: [0, 1e-5, 10],
    sampleSize: 2,
    ecfEvaluations: {
      "0.0": { X: [1, 0] },
      "1e-05": { X: [1, 0, 0.5, 0.1] },
      "10.0": { X: [1, 0] },
    },
    ecfFinalTransformVarVals: { "0.0": { X: 1 }, "1e-05": { X: 2.5 }, "10.0": { X: 3 } },
    ecfNumberOfEvaluations: 2,
    errorMetricMean: 0.05,
    errorMetricStDev: 0.005,
    numberOfSigFigs: 6,
  };

  it("finds a time by its number, however Python wrote it", () => {
    expect(reportedEcf(report, 1, 0)).toEqual({ final_value: 2.5, values: [1, 0, 0.5, 0.1] });
    expect(reportedEcf(report, 2, 0).final_value).toBe(3);
  });

  it("fails for a cell the report does not hold", () => {
    expect(() => reportedEcf(report, 0, 1)).toThrow(/no ECF/);
    expect(() => reportedEcf(report, 9, 0)).toThrow(/no ECF/);
  });
});
