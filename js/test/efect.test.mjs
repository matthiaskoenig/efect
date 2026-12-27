import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { addProjections, EfectError, load } from "../efect.mjs";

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
  assert.equal(modeler.nextSize, 1000);
  const draw = normal(1);
  while (modeler.nextSize !== null) {
    sample.push(replicates(modeler.nextSize - sample.size, draw, 5), { sigFigs: 6 });
    const step = modeler.test(sample);
    assert.equal(step.test.size, sample.size);
  }
  assert.equal(modeler.accepted, true);
  assert.ok(modeler.tests.at(-1).statistic < 0.075);
  // a pilot, and the size it predicts
  assert.ok(modeler.tests.length <= 3);
  assert.equal(modeler.powerLaw.b, -0.5);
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
  const options = { schedule: "doubling", initial_size: n, max_size: n };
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

/** `n` replicates of a random walk `x` at 4 times and a constant `c`: the times depend. */
function walks(n, draw, independent = false) {
  const values = new Float64Array(n * 4 * 2);
  for (let r = 0; r < n; r++) {
    let x = 0;
    for (let t = 0; t < 4; t++) {
      x = independent ? Math.sqrt(t + 1) * draw() : x + draw();
      values[(r * 4 + t) * 2] = x;
      values[(r * 4 + t) * 2 + 1] = 3;
    }
  }
  return values;
}

test("the schedule of doubling is an option of a modeler", () => {
  const modeler = efect.createModeler({ schedule: "doubling" });
  assert.equal(modeler.nextSize, 100);
  assert.throws(() => efect.createModeler({ schedule: "other" }), EfectError);
  assert.throws(() => efect.createModeler({ margin: 0.5 }), /margin/);
  modeler.free();
});

test("the test ks writes the distribution function of every cell, which a curator tests", () => {
  const times = [0, 1, 2, 3];
  const n = efect.sampleSize(8);
  // the bound of Dvoretzky, Kiefer and Wolfowitz for two samples, over the 8 cells
  assert.equal(n, Math.ceil(Math.log((2 * 8) / 0.05) / 0.05 ** 2));
  assert.equal(n, 2308);
  assert.equal(efect.sampleSize(51), 3050);
  assert.equal(efect.sampleSize(8, { tolerance: 0.1, alpha: 0.01 }), 738);
  const sample = efect.createSample(["x", "c"], times);
  sample.push(walks(n, normal(3)), { sigFigs: 6 });
  const report = efect.ksReport(sample);
  assert.equal(report.test, "ks");
  assert.equal(report.sampleSize, n);
  assert.equal(report.distributions.length, 8);
  assert.equal(report.distributions[0].values.length, 201);
  assert.deepEqual(report.distributions[1], { values: [3], counts: [n], exact: true });
  const summary = efect.validateReport(report);
  assert.equal(summary.test, "ks");
  assert.equal(summary.hypotheses, 8);
  assert.equal(summary.halves.consistent, true);
  assert.deepEqual(sample.edf(0, 0, { knots: 200 }), report.distributions[0]);
  assert.deepEqual(efect.edf([3, 1, 2, 2]), { values: [1, 2, 3], counts: [1, 2, 1], exact: true });

  const own = efect.createSample(["x", "c"], times);
  own.push(walks(n + 10, normal(4)));
  const same = efect.compare(report, own);
  assert.equal(same.test, "ks");
  assert.equal(same.reproduced, true);
  assert.equal(same.within_tolerance, true);
  assert.equal(same.cells.length, 8);
  // the same distribution of every cell with another dependence between the times
  const other = efect.createSample(["x", "c"], times);
  other.push(walks(n, normal(4), true));
  assert.equal(efect.compare(report, other).reproduced, true);
  const shifted = efect.createSample(["x", "c"], times);
  shifted.push(walks(n, normal(4)).map((value, i) => (i % 2 === 0 ? value + 0.3 : value)));
  const different = efect.compare(report, shifted);
  assert.equal(different.reproduced, false);
  assert.equal(different.variable, "x");
  assert.ok(different.p_value < 1e-6 && different.rejected >= 1);
  assert.throws(() => efect.compare(report, efect.createSample(["x", "c"], times)), /needs 2308/);

  // a report claims its tolerance: a sample which is too small for it is refused
  const small = efect.createSample(["x", "c"], times);
  small.push(walks(1000, normal(3)));
  assert.throws(() => efect.ksReport(small), /the sample size 1000 is below the 2308 replicates/);
  assert.equal(efect.ksReport(small, { tolerance: 0.1 }).sampleSize, 1000);
  // the tolerance of a comparison: kept for certain, exceeded for certain, or not resolved
  assert.equal(same.exceeds_tolerance, false);
  assert.equal(different.exceeds_tolerance, true);
  assert.equal(different.within_tolerance, false);

  const two = efect.compareSamples(sample, other);
  assert.equal(two.test, "ks");
  assert.ok(two.p_value >= 0.05);
  assert.equal(two.p_value_method, "exact");
});

test("the test joint sees a dependence between the times which no cell shows", () => {
  const times = [0, 1, 2, 3];
  const options = { directions: 32, calibration: 500, seed: 7 };
  const calibration = efect.createSample(["x", "c"], times);
  const draw = normal(5);
  calibration.push(walks(500, draw), { sigFigs: 6 });
  const plan = efect.jointProjector(2, calibration.calibrate(), options);
  assert.equal(plan.dimension, 4);
  assert.deepEqual(plan.constants, [1, 3, 5, 7]);
  assert.equal(plan.hypotheses, 36);
  assert.equal(plan.sample_size, efect.sampleSize(36));
  const sample = efect.createSample(["x", "c"], times);
  sample.push(walks(plan.sample_size, draw), { sigFigs: 6 });
  const report = efect.jointReport(calibration, sample, options);
  assert.equal(report.test, "joint");
  assert.equal(report.projections.length, 32);
  assert.equal(report.constants.length, 4);
  assert.equal(report.calibrationSize, 500);
  const summary = efect.validateReport(report);
  assert.equal(summary.dimension, 4);
  assert.equal(summary.halves.consistent, true);

  const own = efect.createSample(["x", "c"], times);
  own.push(walks(plan.sample_size, normal(6)));
  const same = efect.compare(report, own);
  assert.equal(same.test, "joint");
  assert.equal(same.reproduced, true);
  assert.equal(same.directions.length, 32);
  const other = efect.createSample(["x", "c"], times);
  other.push(walks(plan.sample_size, normal(6), true));
  const different = efect.compare(report, other);
  assert.equal(different.reproduced, false);
  assert.ok(different.worst.direction !== null && different.own.values.length > 0);
  assert.ok(different.energy > 3 * same.energy);
  const two = efect.compareSamples(sample, other, { test: "joint", directions: 32 });
  assert.ok(two.p_value < 1e-6);
  assert.throws(() => efect.compareSamples(sample, other, { test: "efect" }), /not known/);
  assert.throws(() => efect.reportPart(report, 0, 1), /no parts/);
});

test("the tests ks and joint of the parts of a sample are the ones of the sample", async () => {
  const times = [0, 1, 2, 3];
  const ranges = [[0, 1], [1, 3], [3, 4]];
  const variables = ["x", "c"];
  const slice = (all, n, [from, to]) => {
    const values = new Float64Array(n * (to - from) * 2);
    for (let r = 0; r < n; r++) {
      values.set(all.subarray((r * 4 + from) * 2, (r * 4 + to) * 2), r * (to - from) * 2);
    }
    return values;
  };
  const instances = [];
  for (const range of ranges) {
    instances.push({ instance: await load(readFileSync(new URL("../efect.wasm", import.meta.url))), range });
  }
  /** A sample as a whole and as its parts, one in each instance. */
  const held = (all, n) => {
    const whole = efect.createSample(variables, times);
    whole.push(all, { sigFigs: 6 });
    const parts = instances.map(({ instance, range }) => {
      const part = instance.createSample(variables, times.slice(...range));
      part.push(slice(all, n, range), { sigFigs: 6 });
      return { instance, part, range };
    });
    return { whole, parts };
  };
  const draw = normal(8);

  // the test ks
  const n = efect.sampleSize(8);
  const modeler = held(walks(n, draw), n);
  const report = efect.ksReportOfCells({ variables, times, size: n, cells: modeler.parts.flatMap(({ part }) => part.ksCells()) });
  assert.deepEqual(report, efect.ksReport(modeler.whole));
  const curator = held(walks(n, draw), n);
  const statistics = curator.parts.flatMap(({ instance, part, range }) => {
    const piece = efect.reportPart(report, ...range);
    return instance.ksDistances(piece, instance.curatorPrepare(piece, part));
  });
  assert.deepEqual(efect.ksDecide(report, statistics), efect.compare(report, curator.whole));

  // the test joint
  const options = { directions: 16, calibration: 400 };
  const calibration = held(walks(400, draw), 400);
  const constants = { means: [], stdevs: [] };
  for (const { part } of calibration.parts) {
    const { means, stdevs } = part.calibrate();
    constants.means.push(...means);
    constants.stdevs.push(...stdevs);
  }
  assert.deepEqual(constants, calibration.whole.calibrate());
  const plan = efect.jointProjector(2, constants, options);
  const size = plan.sample_size;
  const sample = held(walks(size, draw), size);
  const projections = new Float64Array(16 * size);
  // in the reverse order of the parts: the sums are exact
  for (const { part, range } of [...sample.parts].reverse()) addProjections(projections, part.project(plan.projector, range[0]));
  assert.deepEqual(projections, sample.whole.project(plan.projector));
  const joint = efect.jointReportOfParts(
    {
      variables,
      times,
      calibrationSize: 400,
      projector: plan.projector,
      projections,
      cells: sample.parts.flatMap(({ part, range }) => part.constantCells(plan.projector, { firstTime: range[0] })),
    },
    options,
  );
  assert.deepEqual(joint, efect.jointReport(calibration.whole, sample.whole, options));
  const own = held(walks(size, draw, true), size);
  const total = new Float64Array(16 * size);
  const constant = [];
  for (const { instance, part, range } of own.parts) {
    const prepared = instance.curatorPrepare(joint, part, range);
    assert.deepEqual(prepared.times, times.slice(...range));
    const distances = instance.jointDistances(joint, prepared, range[0]);
    addProjections(total, distances.projections);
    constant.push(...distances.statistics);
  }
  const comparison = efect.jointDecide(joint, total, constant);
  assert.deepEqual(comparison, efect.compare(joint, own.whole));
  assert.equal(comparison.reproduced, false);
});
