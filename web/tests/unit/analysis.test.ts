// The analysis in parts against the analysis of the whole sample, with the real module: a
// worker of the test answers in the thread of the test.

import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

import { type Efect, load } from "efect-core";
import { describe, expect, it } from "vitest";

import { Analysis } from "../../src/engine/analysis";
import type { EfectRequest } from "../../src/engine/messages";
import type { WorkerLike } from "../../src/engine/rpc";

const wasm = readFileSync(createRequire(import.meta.url).resolve("efect-core/efect.wasm"));

/** A worker of the analysis without a thread: its own module, answered in a later task. */
class InlineWorker implements WorkerLike {
  onmessage: ((event: MessageEvent) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  private readonly efect: Promise<Efect> = load(wasm);
  private terminated = false;

  postMessage({ id, request, data }: EfectRequest): void {
    void this.efect.then((efect) => {
      let answer: object;
      try {
        answer = { id, ok: efect.request(request, data) };
      } catch (error) {
        answer = { id, error: (error as Error).message };
      }
      if (!this.terminated) {
        this.onmessage?.({ data: answer } as MessageEvent);
      }
    });
  }

  terminate(): void {
    this.terminated = true;
  }
}

/** A stream of standard normal numbers of a seed (mulberry32 and Box-Muller). */
function normal(seed: number): () => number {
  let a = seed >>> 0;
  const uniform = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return () => Math.sqrt(-2 * Math.log(1 - uniform())) * Math.cos(2 * Math.PI * uniform());
}

const VARIABLES = ["x", "y"];
const TIMES = [0, 1, 2, 3, 4];
const SIZE = 1200;

/** The values of the replicates in the parts of an analysis. */
function values(analysis: Analysis, seed: number, mean: number): Float64Array[] {
  const draw = normal(seed);
  const all = Float64Array.from(
    { length: SIZE * TIMES.length * VARIABLES.length },
    (_, i) => mean + draw() * (1 + (i % 7)),
  );
  return analysis.ranges.map(({ from, to }) => {
    const width = (to - from) * VARIABLES.length;
    const part = new Float64Array(SIZE * width);
    for (let replicate = 0; replicate < SIZE; replicate++) {
      const start = (replicate * TIMES.length + from) * VARIABLES.length;
      part.set(all.subarray(start, start + width), replicate * width);
    }
    return part;
  });
}

async function analysed(parts: number, seed = 5, mean = 3): Promise<Analysis> {
  const analysis = new Analysis(() => new InlineWorker(), TIMES.length, parts);
  await analysis.create(VARIABLES, TIMES);
  await analysis.push(values(analysis, seed, mean), 6);
  return analysis;
}

const OPTIONS = { schedule: "doubling" as const, initial_size: SIZE, max_size: SIZE, sig_figs: 6 };

describe("Analysis", () => {
  it("gives the same answers in one part, in three and in one per time", async () => {
    const answers = [];
    for (const parts of [1, 3, 16]) {
      const analysis = await analysed(parts);
      expect(analysis.ranges).toHaveLength(Math.min(parts, TIMES.length));
      expect(analysis.size).toBe(SIZE);
      const workflow = await analysis.createModeler(OPTIONS);
      const seen: number[] = [];
      const step = await analysis.test(workflow.modeler, {}, (n) => seen.push(n));
      expect(seen.at(-1)).toBe(step.test.evaluations);
      const report = await analysis.report(step.test, { sigFigs: 6 });
      answers.push({
        step,
        report,
        summary: await analysis.summary([0.05, 0.5, 0.95]),
        trajectories: await analysis.trajectories(3),
        ecf: await analysis.ecf(3, 1, {}),
        csv: await analysis.csv(),
      });

      // an own sample of the same distribution reproduces the report, a shifted one does not
      for (const [mean, reproduced] of [
        [3, true],
        [4, false],
      ] as const) {
        const own = await analysed(parts, 6, mean);
        const comparison = await own.compare(report, () => {});
        expect(comparison.reproduced).toBe(reproduced);
        answers.push(comparison);
        // the sample is the one the test took, whose ECF a plot draws
        expect((await own.ecf(4, 0, { count: 100, finalValue: 1 })).values).toHaveLength(200);
        own.terminate();
      }
      analysis.terminate();
    }
    const [one, , , three, , , each] = [...answers];
    expect(three).toEqual(one);
    expect(each).toEqual(one);
    expect(answers[4]).toEqual(answers[1]);
    expect(answers[8]).toEqual(answers[2]);
    expect((one as { report: { simulationTimes: number[] } }).report.simulationTimes).toEqual(
      TIMES,
    );
  });

  it("gives the same reports and comparisons of the tests ks and joint in any parts", async () => {
    const answers = [];
    for (const parts of [1, 3, 16]) {
      const analysis = await analysed(parts);
      expect(await analysis.sampleSize(10, {})).toBe(2398);
      // a report claims its tolerance, which its sample has to support
      await expect(analysis.ksReport({})).rejects.toThrow(
        /the sample size 1200 is below the 2398/u,
      );
      const ks = await analysis.ksReport({ tolerance: 0.1 });
      expect(ks.test).toBe("ks");
      expect(ks.simulationTimes).toEqual(TIMES);
      expect(ks.distributions).toHaveLength(TIMES.length * VARIABLES.length);
      const half = await analysis.edf(3, 1, { knots: 200, from: 0, to: SIZE / 2 });
      expect(half.counts.reduce((sum, count) => sum + count, 0)).toBe(SIZE / 2);

      // the sample becomes the calibration replicates, and other replicates the sample
      const options = { directions: 16, tolerance: 0.1 };
      const plan = await analysis.calibrate(options);
      expect(analysis.size).toBe(0);
      expect(plan.dimension).toBe(TIMES.length * VARIABLES.length);
      await analysis.push(values(analysis, 7, 3), 6);
      const joint = await analysis.jointReport(plan, options);
      expect(joint.report.test).toBe("joint");
      expect(joint.report.calibrationSize).toBe(SIZE);
      expect(joint.projections).toHaveLength(16 * SIZE);
      answers.push({ ks, half, plan, joint });

      for (const [mean, reproduced] of [
        [3, true],
        [4, false],
      ] as const) {
        for (const report of [ks, joint.report]) {
          const own = await analysed(parts, 6, mean);
          const comparison = await own.compare(report, () => {});
          expect(comparison.test).toBe(report.test);
          expect(comparison.reproduced).toBe(reproduced);
          expect(own.size).toBe(SIZE);
          answers.push(comparison);
          expect((await own.edf(4, 0, { knots: 0 })).exact).toBe(true);
          own.terminate();
        }
      }
      analysis.terminate();
    }
    expect(answers.slice(5, 10)).toEqual(answers.slice(0, 5));
    expect(answers.slice(10, 15)).toEqual(answers.slice(0, 5));
  });
});
