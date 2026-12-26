import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { EfectError, load } from "../efect.mjs";

const efect = await load(readFileSync(new URL("../efect.wasm", import.meta.url)));

/** A stream of standard normal numbers of a seed (mulberry32 and Box-Muller). */
function normal(seed) {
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

/** `n` replicates of a normal value and its square. */
function replicates(n, draw, mean) {
  const values = new Float64Array(2 * n);
  for (let i = 0; i < n; i++) {
    const x = mean + draw();
    values[2 * i] = x;
    values[2 * i + 1] = x * x;
  }
  return values;
}

test("a modeler grows a sample to the convergence point and a curator tests the report", () => {
  const sample = efect.createSample(["x"], [0, 1]);
  const modeler = efect.createModeler();
  const draw = normal(1);
  while (modeler.nextSize !== null) {
    sample.push(replicates(modeler.nextSize - sample.size, draw, 5), { sigFigs: 6 });
    const step = modeler.test(sample);
    assert.equal(step.test.size, sample.size);
  }
  assert.equal(modeler.accepted, true);
  assert.ok(modeler.tests.at(-1).statistic < 0.075);
  const report = modeler.report(sample);
  assert.equal(report.sampleSize, sample.size / 2);
  assert.deepEqual(efect.validateReport(report).variables, ["x"]);

  for (const [mean, reproduced] of [[5, true], [5.5, false]]) {
    const own = efect.createSample(["x"], [0, 1]);
    own.push(replicates(sample.size, normal(2), mean));
    const comparison = efect.compare(report, own);
    assert.equal(comparison.reproduced, reproduced);
    own.free();
  }

  const summary = sample.summary([0.05, 0.5, 0.95]);
  assert.ok(Math.abs(summary.mean[0] - 5) < 0.1);
  assert.equal(summary.quantiles.length, 3);
  assert.equal(sample.ecf(0, 0).values.length, 200);
  assert.equal(sample.trajectories(2).values.length, 4);
  const read = efect.sampleFromCsv(sample.csv());
  assert.equal(read.size, sample.size);
  assert.ok(Math.abs(efect.test(read).mean - modeler.tests.at(-1).mean) < 0.01);
  read.free();
  modeler.free();
  sample.free();
});

test("a refusal is an error with its reason", () => {
  assert.throws(() => efect.createSample([], []), EfectError);
  assert.throws(() => efect.validateReport({}), /missing/);
  assert.throws(() => efect.request({ op: "nothing" }), /no operation/);
  assert.equal(efect.about().efect_level, 0);
});

test("a sample larger than the first memory crosses the boundary", () => {
  // the pushes grow the memory of the module, which detaches the views of a call before
  const times = Array.from({ length: 50 }, (_, i) => i);
  const sample = efect.createSample(["a", "b"], times);
  const draw = normal(3);
  for (let k = 0; k < 20; k++) {
    const values = new Float64Array(1000 * 100);
    for (let i = 0; i < values.length; i++) values[i] = draw();
    sample.push(values);
  }
  assert.equal(sample.size, 20000);
  assert.equal(sample.summary().mean.length, 100);
  sample.free();
});

test("a sample in parts of its times gives the test, the report and the comparison of the whole", async () => {
  // every part lives in an instance of its own, as in the workers of a page
  const times = [0, 1, 2, 3, 4];
  const ranges = [[0, 2], [2, 3], [3, 5]];
  const n = 2000;
  const draw = normal(7);
  const all = new Float64Array(n * times.length * 2);
  for (let i = 0; i < all.length; i++) all[i] = 3 + draw() * (1 + (i % 10));
  /** The values of the times of a range: by replicate, time and variable. */
  const slice = ([from, to]) => {
    const values = new Float64Array(n * (to - from) * 2);
    for (let r = 0; r < n; r++) {
      values.set(all.subarray((r * times.length + from) * 2, (r * times.length + to) * 2), r * (to - from) * 2);
    }
    return values;
  };
  const whole = efect.createSample(["x", "y"], times);
  whole.push(all, { sigFigs: 6 });
  const parts = [];
  for (const range of ranges) {
    const instance = await load(readFileSync(new URL("../efect.wasm", import.meta.url)));
    const part = instance.createSample(["x", "y"], times.slice(...range));
    part.push(slice(range), { sigFigs: 6 });
    parts.push({ instance, part, range });
  }
  /** The sampling of the samples, one of each part, increment by increment. */
  const sampled = (samples, sampling = {}) => {
    const sampler = efect.createSampler(n, sampling);
    while (sampler.next !== null) {
      const errors = samples.map((sample) => sample.testIncrement(sampler.next, sampling));
      sampler.push(errors[0].map((_, i) => Math.max(...errors.map((list) => list[i]))));
    }
    return sampler;
  };

  // the test for reproducibility
  assert.deepEqual(sampled(parts.map(({ part }) => part)).finish(), efect.test(whole));

  // the workflow of a modeler and its report
  const options = { initial_size: n, max_size: n };
  const expected = efect.createModeler(options);
  const step = expected.test(whole);
  const modeler = efect.createModeler(options);
  assert.deepEqual(modeler.record(sampled(parts.map(({ part }) => part))), step);
  const test = { errorMean: step.test.mean, errorStdev: step.test.stdev, sigFigs: 6 };
  const report = efect.mergeReports(parts.map(({ part }) => part.report(test)));
  assert.deepEqual(report, expected.report(whole));

  // the test of a curator
  const sampling = efect.curatorSampling(report);
  const prepared = parts.map(({ instance, part, range }) => {
    const piece = efect.reportPart(report, ...range);
    const own = instance.curatorPrepare(piece, part);
    return { own, distance: instance.curatorDistance(piece, own) };
  });
  assert.equal(prepared[0].own.size, n);
  const comparison = efect.curatorDecide(
    prepared.map(({ distance }) => distance),
    sampled(prepared.map(({ own }) => own), sampling),
  );
  assert.deepEqual(comparison, efect.compare(report, whole));
});
