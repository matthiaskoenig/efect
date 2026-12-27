// efect: the reproducibility of stochastic simulations, in a page or in Node.
//
//   import { load } from "efect-core";
//   const efect = await load(new URL("./efect.wasm", import.meta.url));
//   const sample = efect.createSample(["X"], [0, 1, 2]);
//   sample.push(values);                       // Float64Array: replicate, time, variable
//   const errors = efect.test(sample);         // the test for reproducibility
//
// Samples are compared by one of three tests: `efect` (the empirical characteristic
// function of every cell, with `createModeler`), `ks` (the empirical distribution function
// of every cell, with `ksReport`) and `joint` (the distribution functions of projections of
// whole replicates, with `jointReport`). `compare` tests a report of any of them.
//
// The module this wraps is built for `wasm32-unknown-unknown` and declares no imports, so it
// reaches no network, no file and no clock. There is no generated glue: the interface is the
// C ABI of `allocate`, `call` and `deallocate` (`crates/wasm/src/lib.rs`), and this file is
// the whole of the JavaScript side.
//
// Two things about the boundary:
//
//   - A request crosses as the bytes of its UTF-8 JSON and its numbers as doubles in the
//     memory of the module. A length of a text is a count of bytes, never of characters.
//   - A call may grow the memory of the module, which detaches every ArrayBuffer onto it. No
//     view of `memory.buffer` is held across a call.
//
// The simulations are not part of the module. A page simulates replicates with the engine of
// sbmlsim-core in its own workers and pushes their values into a sample.

/** The size of a `usize` in `wasm32`, which `call` writes the length of the answer as. */
const WORD = 4;

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** The module refused a request: the reason is the message. */
export class EfectError extends Error {
  constructor(message) {
    super(message);
    this.name = "EfectError";
  }
}

/**
 * The evaluation of an ECF: its number of evaluations (100) and of periods of its domain (5).
 *
 * @typedef {{count?: number, periods?: number}} EcfOptions
 */

/**
 * The sampling of the EFECT error in the test for reproducibility.
 *
 * @typedef {{ecf?: EcfOptions, increment?: number, tolerance?: number, max_evaluations?: number, seed?: number}} SamplingOptions
 */

/**
 * The workflow of a modeler: the EFECT convergence point (the mean plus `deviations`
 * standard deviations of the EFECT error below `threshold`) and the sizes of the sample.
 *
 * The sizes follow `schedule`: `"pilot"` (the default) tests a pilot sample of `pilot_size`
 * replicates (1000), predicts the size from its statistic times `margin` (1.06) and confirms
 * it with one test; `"doubling"` doubles `initial_size` (100) and then fits a power law.
 *
 * @typedef {{sampling?: SamplingOptions, threshold?: number, deviations?: number, schedule?: "pilot"|"doubling", pilot_size?: number, margin?: number, initial_size?: number, growth?: number, max_size?: number, sig_figs?: number}} ModelerOptions
 */

/**
 * An empirical distribution function (EDF): ascending `values` and for each the number of
 * values of the sample above the value before and up to it. `exact` says that the values
 * are all distinct values of the sample; otherwise they are quantiles of it.
 *
 * @typedef {{values: number[], counts: number[], exact: boolean}} Edf
 */

/**
 * The options of the test `ks`: the tolerance, the largest difference of two distribution
 * functions (0.05), the level `alpha` (0.05), the largest number of `knots` of a
 * distribution function of a report (200, 0 keeps every value) and the significant figures
 * (6).
 *
 * @typedef {{tolerance?: number, alpha?: number, knots?: number, sig_figs?: number}} KsOptions
 */

/**
 * The options of the test `joint`: the ones of the test `ks`, the number of `directions`
 * (64) and their `seed` (0), and the number of `calibration` replicates (1000).
 *
 * @typedef {KsOptions & {directions?: number, calibration?: number, seed?: number}} JointOptions
 */

/**
 * A cell of the sample of a modeler: its EDF and the statistic of its halves.
 *
 * @typedef {{edf: Edf, halves: number}} Cell
 */

/**
 * The statistic of Kolmogorov and Smirnov of an EDF of a report and a sample: `lower` is
 * the statistic of an exact EDF and a lower bound for a compressed one, `upper` an upper
 * bound.
 *
 * @typedef {{lower: number, upper: number}} KsStatistic
 */

/**
 * The projection of the test `joint`: the directions of a seed and the mean and the
 * standard deviation of every cell.
 *
 * @typedef {{directions: number, seed: number, variables: number, means: number[], stdevs: number[]}} Projector
 */

/**
 * The test of one hypothesis of a comparison: a cell, or a direction of the test `joint`.
 *
 * @typedef {{statistic: number, upper: number, p_value: number, adjusted: number}} HypothesisTest
 */

/**
 * The result of the test of a curator of the test `ks`. The largest difference of the
 * distribution functions is `statistic` at least and `upper` at most: it is within the
 * tolerance of the report for certain (`within_tolerance`), exceeds it for certain
 * (`exceeds_tolerance`), or the compressed functions of the report do not resolve it.
 *
 * @typedef {{test: "ks", statistic: number, upper: number, time: number, variable: string, p_value: number, alpha: number, reproduced: boolean, rejected: number, tolerance: number, within_tolerance: boolean, exceeds_tolerance: boolean, sample_size: number, variable_statistics: number[], cells: HypothesisTest[]}} KsComparison
 */

/**
 * The result of the test of a curator of the test `joint`.
 *
 * @typedef {{test: "joint", statistic: number, upper: number, energy: number, energy_low: number, energy_high: number, worst: {direction: number|null, time: number|null, variable: string|null}, p_value: number, alpha: number, reproduced: boolean, rejected: number, tolerance: number, within_tolerance: boolean, exceeds_tolerance: boolean, sample_size: number, dimension: number, directions: HypothesisTest[], energies: number[], constants: HypothesisTest[], own: Edf|null}} JointComparison
 */

/**
 * The test for reproducibility of one size of a sample.
 *
 * @typedef {{size: number, mean: number, stdev: number, evaluations: number, statistic: number, accepted: boolean}} SizeTest
 */

/**
 * The evaluations of the EFECT error of a test for reproducibility.
 *
 * @typedef {{size: number, errors: number[], mean: number, stdev: number, change: number, converged: boolean}} ErrorSample
 */

/**
 * The state of a workflow after a test.
 *
 * @typedef {{test: SizeTest, tests: SizeTest[], next_size: number|null, accepted: boolean, power_law: {a: number, b: number}|null, errors: number[]}} ModelerStep
 */

/**
 * The result of the test of a curator.
 *
 * @typedef {{error: number, time: number, variable: string, variable_errors: number[], p_value: number, alpha: number, reproduced: boolean, reproducibility: ErrorSample}} Comparison
 */

/**
 * The distance of a random half of the sample of a curator to a report, or of their parts.
 *
 * @typedef {{error: number, time: number, variable: string, variable_errors: number[]}} Distance
 */

/** A sample in the module: the results of the replicates of a stochastic simulation. */
export class Sample {
  /** @hideconstructor */
  constructor(efect, handle, variables, times, size = 0) {
    this.efect = efect;
    this.handle = handle;
    /** The names of the variables. @type {string[]} */
    this.variables = variables;
    /** The simulation times. @type {number[]} */
    this.times = times;
    /** The number of replicates. @type {number} */
    this.size = size;
  }

  /**
   * Appends replicates. `values` holds for each replicate its trajectory, a row per time with
   * a value per variable. With `sigFigs` the values are rounded to as many significant
   * figures.
   *
   * @param {Float64Array|number[]} values
   * @param {{sigFigs?: number}} [options]
   * @returns {number} the size of the sample
   */
  push(values, { sigFigs } = {}) {
    const request = { op: "sample_push", sample: this.handle };
    if (sigFigs !== undefined) request.sig_figs = sigFigs;
    this.size = this.efect.request(request, values).size;
    return this.size;
  }

  /**
   * The statistics of every cell: `mean`, `stdev` and one list per quantile, each by time
   * and, within a time, by variable.
   *
   * @param {number[]} [quantiles]
   */
  summary(quantiles = []) {
    return this.efect.request({ op: "sample_summary", sample: this.handle, quantiles });
  }

  /**
   * The values of the first `count` replicates, by replicate, time and variable.
   *
   * @param {number} count
   * @returns {{count: number, values: number[]}}
   */
  trajectories(count) {
    return this.efect.request({ op: "sample_trajectories", sample: this.handle, count });
  }

  /**
   * The ECF of the variable of the index `variable` at the time of the index `time`: the
   * real and the imaginary part of every evaluation, interleaved, and the final value of the
   * transform variable. `finalValue` evaluates up to a given value (the one of a report),
   * `size` takes the first replicates only.
   *
   * @param {number} time
   * @param {number} variable
   * @param {{options?: EcfOptions, finalValue?: number, size?: number}} [options]
   * @returns {{final_value: number, values: number[]}}
   */
  ecf(time, variable, { options = {}, finalValue, size } = {}) {
    const request = { op: "ecf", sample: this.handle, time, variable, options };
    if (finalValue !== undefined) request.final_value = finalValue;
    if (size !== undefined) request.size = size;
    return this.efect.request(request);
  }

  /**
   * The evaluations of the EFECT error of one increment of the test for reproducibility.
   *
   * The halves of an evaluation depend on the size of the sample, the seed and the increment
   * only. The evaluations of a sample which is held in parts (samples of the same replicates
   * with a part of the times each) are therefore the largest ones of its parts, evaluation
   * by evaluation, and the parts are evaluated at the same time in several instances.
   *
   * @param {number} increment the index of the increment, `next` of a sampler
   * @param {SamplingOptions} [sampling]
   * @returns {number[]}
   */
  testIncrement(increment, sampling = {}) {
    return this.efect.request({ op: "test_increment", sample: this.handle, sampling, increment }).errors;
  }

  /**
   * The EFECT report of the first half of the sample, or of a part of one, with the mean and
   * the standard deviation of the EFECT error of its test. The reports of the parts of a
   * sample are merged with `efect.mergeReports`.
   *
   * @param {{errorMean: number, errorStdev: number, sigFigs: number, options?: EcfOptions}} test
   * @returns {object}
   */
  report({ errorMean, errorStdev, sigFigs, options = {} }) {
    return this.efect.request({
      op: "report_of_sample",
      sample: this.handle,
      options,
      error_mean: errorMean,
      error_stdev: errorStdev,
      sig_figs: sigFigs,
    }).report;
  }

  /**
   * The empirical distribution function of the variable of the index `variable` at the time
   * of the index `time`, with `knots` values at most (0 keeps every value), of the
   * replicates from `from` to before `to`.
   *
   * @param {number} time
   * @param {number} variable
   * @param {{knots?: number, from?: number, to?: number}} [options]
   * @returns {Edf}
   */
  edf(time, variable, { knots = 0, from, to } = {}) {
    const request = { op: "sample_edf", sample: this.handle, time, variable, knots };
    if (from !== undefined) request.from = from;
    if (to !== undefined) request.to = to;
    return this.efect.request(request);
  }

  /**
   * The cells of the sample, or of a part of one, for a report of the test `ks`: the EDF of
   * every cell and the statistic of its halves. The cells of the parts of a sample, in the
   * order of their times, make its report with `efect.ksReportOfCells`.
   *
   * @param {number} [knots]
   * @returns {Cell[]}
   */
  ksCells(knots = 200) {
    return this.efect.request({ op: "ks_cells", sample: this.handle, knots }).cells;
  }

  /**
   * The mean and the standard deviation of every cell: the constants of the test `joint`,
   * of a sample of calibration replicates. The constants of the parts of a sample are the
   * ones of the sample, part after part.
   *
   * @returns {{means: number[], stdevs: number[]}}
   */
  calibrate() {
    return this.efect.request({ op: "joint_calibrate", sample: this.handle });
  }

  /**
   * The projections of the replicates: for every direction of `projector` the values of the
   * replicates, direction after direction. Of a part of a sample, which is at the times
   * from the index `firstTime` on, they are the part of the sums: the projections of the
   * parts add up exactly, in any order (`addProjections`).
   *
   * @param {Projector} projector
   * @param {number} [firstTime]
   * @returns {Float64Array}
   */
  project(projector, firstTime = 0) {
    const request = { op: "joint_project", projector, sample: this.handle, first_time: firstTime };
    return Float64Array.from(this.efect.request(request).projections);
  }

  /**
   * The cells without variance in the calibration replicates, which the test `joint` does
   * not project but tests one by one: of the sample, or of a part of one at the times from
   * the index `firstTime` on.
   *
   * @param {Projector} projector
   * @param {{firstTime?: number, knots?: number}} [options]
   * @returns {Cell[]}
   */
  constantCells(projector, { firstTime = 0, knots = 200 } = {}) {
    const request = { op: "joint_constant_cells", projector, sample: this.handle, first_time: firstTime, knots };
    return this.efect.request(request).cells;
  }

  /** The sample as comma separated values. @returns {string} */
  csv() {
    return this.efect.request({ op: "sample_csv", sample: this.handle }).csv;
  }

  /** Gives the memory of the sample back. The sample is not used afterwards. */
  free() {
    this.efect.request({ op: "sample_drop", sample: this.handle });
  }
}

/**
 * The sampling of the test for reproducibility of a sample which is evaluated in parts.
 *
 *   const sampler = efect.createSampler(size, sampling);
 *   while (sampler.next !== null) {
 *     const errors = parts.map((part) => part.testIncrement(sampler.next, sampling));
 *     sampler.push(largest(errors));          // evaluation by evaluation
 *   }
 *   const test = sampler.finish();            // or modeler.record(sampler)
 */
export class Sampler {
  /** @hideconstructor */
  constructor(efect, state) {
    this.efect = efect;
    this.handle = state.sampler;
    this.update(state);
  }

  update(state) {
    /** The increment to evaluate next, `null` once the sampling ended. @type {number|null} */
    this.next = state.next;
    /** The evaluations so far. @type {number} */
    this.evaluations = state.evaluations;
    /** The change of the mean by the last increment, `null` before two increments. @type {number|null} */
    this.change = state.change;
  }

  /**
   * Takes the evaluations of the next increment.
   *
   * @param {Float64Array|number[]} errors
   */
  push(errors) {
    this.update(this.efect.request({ op: "sampler_push", sampler: this.handle }, errors));
  }

  /**
   * Ends the sampling and gives its evaluations. The sampler is not used afterwards.
   *
   * @returns {ErrorSample}
   */
  finish() {
    return this.efect.request({ op: "sampler_finish", sampler: this.handle });
  }
}

/**
 * The workflow of a modeler: test a sample at increasing sizes until it is reproducible.
 *
 *   const modeler = efect.createModeler();
 *   while (modeler.nextSize !== null) {
 *     sample.push(await simulate(sample.size, modeler.nextSize), { sigFigs: 6 });
 *     modeler.test(sample);
 *   }
 *   if (modeler.accepted) report = modeler.report(sample);
 */
export class Modeler {
  /** @hideconstructor */
  constructor(efect, state) {
    this.efect = efect;
    this.handle = state.modeler;
    this.update(state);
  }

  update(state) {
    /** The sizes tested so far. @type {SizeTest[]} */
    this.tests = state.tests;
    /** The size to test next, `null` once a size is accepted or the largest was tested. @type {number|null} */
    this.nextSize = state.next_size;
    /** Whether the last size was accepted. @type {boolean} */
    this.accepted = state.accepted;
    /**
     * The power law `a n^b` of the statistic over the sizes: of the schedule `"pilot"` the
     * law of `b = -0.5` through the last test, of `"doubling"` the fit of three sizes at
     * least.
     */
    this.powerLaw = state.power_law;
  }

  /**
   * Tests `sample`, which has the next size, for reproducibility.
   *
   * @param {Sample} sample
   * @returns {ModelerStep}
   */
  test(sample) {
    const step = this.efect.request({ op: "modeler_test", modeler: this.handle, sample: sample.handle });
    this.update(step);
    return step;
  }

  /**
   * Takes a sampling of the next size, evaluated in parts, as its test. The sampler is not
   * used afterwards.
   *
   * @param {Sampler} sampler
   * @returns {ModelerStep}
   */
  record(sampler) {
    const step = this.efect.request({ op: "modeler_record", modeler: this.handle, sampler: sampler.handle });
    this.update(step);
    return step;
  }

  /**
   * The EFECT report of `sample`, the sample of the last test: an object of the JSON of
   * `libSSR`.
   *
   * @param {Sample} sample
   * @returns {object}
   */
  report(sample) {
    return this.efect.request({ op: "modeler_report", modeler: this.handle, sample: sample.handle }).report;
  }

  /** Gives the memory of the workflow back. */
  free() {
    this.efect.request({ op: "modeler_drop", modeler: this.handle });
  }
}

/** The module, instantiated. */
export class Efect {
  /** @hideconstructor */
  constructor(instance) {
    this.exports = instance.exports;
  }

  /**
   * One request to the module: an operation of `crates/wasm/src/lib.rs` with its numbers.
   *
   * @param {object} request
   * @param {Float64Array|number[]} [data]
   * @returns {any} the answer
   */
  request(request, data = []) {
    const { allocate, deallocate, call, memory } = this.exports;
    const text = encoder.encode(JSON.stringify(request));
    const numbers = data instanceof Float64Array ? data : Float64Array.from(data);
    const textPointer = allocate(text.length);
    const dataBytes = numbers.length * 8;
    const dataPointer = dataBytes > 0 ? allocate(dataBytes) : 0;
    const lengthPointer = allocate(WORD);
    if (textPointer === 0 || lengthPointer === 0 || (dataBytes > 0 && dataPointer === 0)) {
      deallocate(textPointer, text.length);
      deallocate(dataPointer, dataBytes);
      deallocate(lengthPointer, WORD);
      throw new EfectError("the module has no memory for the request");
    }
    let answerText;
    try {
      // the views are made after every allocation, which may have grown the memory
      new Uint8Array(memory.buffer, textPointer, text.length).set(text);
      if (dataBytes > 0) new Float64Array(memory.buffer, dataPointer, numbers.length).set(numbers);
      const answer = call(textPointer, text.length, dataPointer, numbers.length, lengthPointer);
      const length = new DataView(memory.buffer).getUint32(lengthPointer, true);
      if (answer === 0) throw new EfectError("the module has no memory for the answer");
      answerText = decoder.decode(new Uint8Array(memory.buffer, answer, length));
      deallocate(answer, length);
    } finally {
      deallocate(textPointer, text.length);
      deallocate(dataPointer, dataBytes);
      deallocate(lengthPointer, WORD);
    }
    const parsed = JSON.parse(answerText);
    if (parsed.error !== undefined) throw new EfectError(parsed.error);
    return parsed.ok;
  }

  /** The versions of the module. @returns {{version: string, efect_level: number, efect_version: number}} */
  about() {
    return this.request({ op: "about" });
  }

  /**
   * A new empty sample of the variables and the simulation times.
   *
   * @param {string[]} variables
   * @param {number[]} times
   * @returns {Sample}
   */
  createSample(variables, times) {
    const { sample } = this.request({ op: "sample_create", variables, times });
    return new Sample(this, sample, [...variables], [...times]);
  }

  /**
   * A sample of comma separated values with the header `replicate,time,<variables>`.
   *
   * @param {string} csv
   * @returns {Sample}
   */
  sampleFromCsv(csv) {
    const { sample, variables, times, size } = this.request({ op: "sample_from_csv", csv });
    return new Sample(this, sample, variables, times, size);
  }

  /**
   * The test for reproducibility of a sample.
   *
   * @param {Sample} sample
   * @param {SamplingOptions} [sampling]
   * @returns {ErrorSample}
   */
  test(sample, sampling = {}) {
    return this.request({ op: "test", sample: sample.handle, sampling });
  }

  /**
   * A new workflow of a modeler.
   *
   * @param {ModelerOptions} [options]
   * @returns {Modeler}
   */
  createModeler(options = {}) {
    return new Modeler(this, this.request({ op: "modeler_create", options }));
  }

  /**
   * The test of a curator: whether `sample` reproduces `report`, by the test of the report.
   * The sample has twice the reported sample size at least for a report of the test `efect`
   * and the reported size at least for one of the tests `ks` and `joint`. The answer names
   * its `test`.
   *
   * @param {object} report the JSON of a report
   * @param {Sample} sample
   * @param {{sampling?: SamplingOptions, alpha?: number}} [options] the sampling is the one
   *   of the test `efect`
   * @returns {Comparison|KsComparison|JointComparison}
   */
  compare(report, sample, options = {}) {
    return this.request({ op: "compare", report, sample: sample.handle, options });
  }

  /**
   * A new sampling of the test for reproducibility of a sample of `size` replicates.
   *
   * @param {number} size
   * @param {SamplingOptions} [sampling]
   * @returns {Sampler}
   */
  createSampler(size, sampling = {}) {
    return new Sampler(this, this.request({ op: "sampler_create", size, sampling }));
  }

  /**
   * The part of a report of the test `efect` or `ks` at the times of the indices from `from`
   * to before `to`.
   *
   * @param {object} report
   * @param {number} from
   * @param {number} to
   * @returns {object}
   */
  reportPart(report, from, to) {
    return this.request({ op: "report_part", report, from, to }).report;
  }

  /**
   * The report of its parts, in the order of their times.
   *
   * @param {object[]} reports
   * @returns {object}
   */
  mergeReports(reports) {
    return this.request({ op: "report_merge", reports }).report;
  }

  /**
   * The sampling of the test for reproducibility of a curator: the ECF evaluations are the
   * ones of the report.
   *
   * @param {object} report
   * @param {{sampling?: SamplingOptions, alpha?: number}} [options]
   * @returns {SamplingOptions}
   */
  curatorSampling(report, options = {}) {
    return this.request({ op: "curator_sampling", report, options });
  }

  /**
   * The sample of a curator as the test takes it, a new sample: the variables and the times
   * of `report` (or of a part of one), the first replicates up to the size of the test
   * (twice the reported sample size of the test `efect`, the reported size of the tests `ks`
   * and `joint`), rounded to the significant figures of the report.
   *
   * A report of the test `joint` has no parts: `times` names the indices of the times of
   * the report, from the first to before the second, which a part of a sample is at.
   *
   * @param {object} report
   * @param {Sample} sample
   * @param {[number, number]} [times]
   * @returns {Sample}
   */
  curatorPrepare(report, sample, times) {
    const request = { op: "curator_prepare", report, sample: sample.handle };
    if (times !== undefined) [request.from, request.to] = times;
    const answer = this.request(request);
    return new Sample(this, answer.sample, [...report.variableNames], answer.times, answer.size);
  }

  /**
   * The distance of a random half of a prepared sample to a report, or of their parts.
   *
   * @param {object} report
   * @param {Sample} sample a sample of `curatorPrepare`
   * @param {number} [seed] the seed of the sampling of the curator
   * @returns {Distance}
   */
  curatorDistance(report, sample, seed = 0) {
    return this.request({ op: "curator_distance", report, sample: sample.handle, seed });
  }

  /**
   * The result of a curator from the distances of the parts, in any order, and the sampling
   * of the test for reproducibility of the prepared sample, which ends. It is the result of
   * `compare` of the whole sample.
   *
   * @param {Distance[]} distances
   * @param {Sampler} sampler
   * @param {number} [alpha]
   * @returns {Comparison}
   */
  curatorDecide(distances, sampler, alpha = 0.05) {
    return this.request({ op: "curator_decide", distances, sampler: sampler.handle, alpha });
  }

  /**
   * Checks a report of any test and gives its summary, which names its `test`; throws for a
   * report which is not valid.
   *
   * @param {object} report
   */
  validateReport(report) {
    return this.request({ op: "report_validate", report });
  }

  /**
   * The sample size of the tests `ks` and `joint`: the smallest even size at which two
   * independent samples of a model differ by at most `tolerance` in every one of
   * `hypotheses` distribution functions with the probability `1 - alpha` at least.
   *
   * @param {number} hypotheses the cells of the test `ks`
   * @param {{tolerance?: number, alpha?: number}} [options]
   * @returns {number}
   */
  sampleSize(hypotheses, { tolerance = 0.05, alpha = 0.05 } = {}) {
    return this.request({ op: "sample_size", hypotheses, tolerance, alpha }).sample_size;
  }

  /**
   * The empirical distribution function of `values` with `knots` values at most; 0 keeps
   * every value.
   *
   * @param {Float64Array|number[]} values
   * @param {number} [knots]
   * @returns {Edf}
   */
  edf(values, knots = 0) {
    return this.request({ op: "edf", knots }, values);
  }

  /**
   * The report of the test `ks` of `sample`, which has the size `sampleSize` of its cells:
   * the empirical distribution function of every cell.
   *
   * @param {Sample} sample
   * @param {KsOptions} [options]
   * @returns {object}
   */
  ksReport(sample, options = {}) {
    return this.request({ op: "ks_report_of_sample", sample: sample.handle, options }).report;
  }

  /**
   * The report of the test `ks` from the cells of all parts of a sample (`sample.ksCells`),
   * in the order of their times.
   *
   * @param {{variables: string[], times: number[], size: number, cells: Cell[]}} sample
   * @param {KsOptions} [options]
   * @returns {object}
   */
  ksReportOfCells({ variables, times, size, cells }, options = {}) {
    return this.request({ op: "ks_report", variables, times, size, options, cells }).report;
  }

  /**
   * The statistic of every cell of a prepared sample against a report of the test `ks`, or
   * of their parts.
   *
   * @param {object} report
   * @param {Sample} sample a sample of `curatorPrepare`
   * @returns {KsStatistic[]}
   */
  ksDistances(report, sample) {
    return this.request({ op: "ks_distances", report, sample: sample.handle }).statistics;
  }

  /**
   * The result of a curator of the test `ks` from the statistics of all cells, in the order
   * of the report. It is the result of `compare` of the whole sample.
   *
   * @param {object} report
   * @param {KsStatistic[]} statistics
   * @param {number} [alpha]
   * @returns {KsComparison}
   */
  ksDecide(report, statistics, alpha = 0.05) {
    return this.request({ op: "ks_decide", report, statistics, alpha });
  }

  /**
   * The projection of the test `joint` from the constants of all cells (`sample.calibrate`
   * of the calibration replicates), with the `dimension` it projects, the cells without
   * variance (`constants`), its number of `hypotheses` and the `sample_size` of its report.
   *
   * @param {number} variables the number of variables
   * @param {{means: number[], stdevs: number[]}} constants
   * @param {JointOptions} [options]
   * @returns {{projector: Projector, dimension: number, hypotheses: number, constants: number[], sample_size: number}}
   */
  jointProjector(variables, { means, stdevs }, options = {}) {
    return this.request({ op: "joint_projector", variables, means, stdevs, options });
  }

  /**
   * The report of the test `joint` of `sample` with the constants of `calibration`, a
   * sample of other replicates: the empirical distribution functions of the projections of
   * the replicates on the directions.
   *
   * @param {Sample} calibration
   * @param {Sample} sample
   * @param {JointOptions} [options]
   * @returns {object}
   */
  jointReport(calibration, sample, options = {}) {
    const request = { op: "joint_report_of_samples", calibration: calibration.handle, sample: sample.handle, options };
    return this.request(request).report;
  }

  /**
   * The report of the test `joint` from its pieces: the projections of the sample, the ones
   * of its parts added up, and its cells without variance, of all parts in the order of
   * their times.
   *
   * @param {{variables: string[], times: number[], calibrationSize: number, projector: Projector, projections: Float64Array, cells?: Cell[]}} pieces
   * @param {JointOptions} [options]
   * @returns {object}
   */
  jointReportOfParts({ variables, times, calibrationSize, projector, projections, cells = [] }, options = {}) {
    const request = { op: "joint_report", variables, times, calibration_size: calibrationSize, options, projector, cells };
    return this.request(request, projections).report;
  }

  /**
   * The pieces of the test of a curator of the test `joint`, of a prepared sample or of the
   * part of one at the times from the index `firstTime` on: its projections on the
   * directions of the report and the statistics of its cells without variance.
   *
   * @param {object} report
   * @param {Sample} sample a sample of `curatorPrepare`
   * @param {number} [firstTime]
   * @returns {{projections: Float64Array, statistics: KsStatistic[]}}
   */
  jointDistances(report, sample, firstTime = 0) {
    const request = { op: "joint_distances", report, sample: sample.handle, first_time: firstTime };
    const { projections, statistics } = this.request(request);
    return { projections: Float64Array.from(projections), statistics };
  }

  /**
   * The result of a curator of the test `joint` from the projections of the sample, the
   * ones of its parts added up, and the statistics of the cells without variance of all
   * parts in the order of their times. It is the result of `compare` of the whole sample.
   *
   * @param {object} report
   * @param {Float64Array} projections
   * @param {KsStatistic[]} [statistics]
   * @param {number} [alpha]
   * @returns {JointComparison}
   */
  jointDecide(report, projections, statistics = [], alpha = 0.05) {
    return this.request({ op: "joint_decide", report, statistics, alpha }, projections);
  }

  /**
   * Compares two samples of the same variables and times by the test `ks` (every cell) or
   * `joint` (projections of whole replicates, standardized with the pooled sample).
   *
   * @param {Sample} a
   * @param {Sample} b
   * @param {{test?: "ks"|"joint", directions?: number, seed?: number}} [options]
   */
  compareSamples(a, b, { test = "ks", directions = 64, seed = 0 } = {}) {
    return this.request({ op: "compare_samples", a: a.handle, b: b.handle, test, directions, seed });
  }
}

/**
 * Adds the projections `part` of a part of the times of a sample to `total`. The
 * projections are rounded so that these sums are exact: every order gives the same bits.
 *
 * @param {Float64Array} total
 * @param {Float64Array} part
 * @returns {Float64Array} `total`
 */
export function addProjections(total, part) {
  if (total.length !== part.length) throw new EfectError("the projections are not of one size");
  for (let i = 0; i < total.length; i++) total[i] += part[i];
  return total;
}

/**
 * Loads the module.
 *
 * @param {URL|string|Response|Promise<Response>|BufferSource|WebAssembly.Module} source the
 *   module: where to fetch it, a response, its bytes or a compiled module
 * @returns {Promise<Efect>}
 */
export async function load(source) {
  let module;
  if (source instanceof WebAssembly.Module) {
    module = source;
  } else if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) {
    module = await WebAssembly.compile(source);
  } else {
    const response = await (source instanceof URL || typeof source === "string" ? fetch(source) : source);
    if (!response.ok) throw new EfectError(`the module was not fetched: ${response.status} ${response.statusText}`);
    module = await WebAssembly.compile(await response.arrayBuffer());
  }
  return new Efect(await WebAssembly.instantiate(module, {}));
}
