// efect: the reproducibility of stochastic simulations, in a page or in Node.
//
//   import { load } from "efect";
//   const efect = await load(new URL("./efect.wasm", import.meta.url));
//   const sample = efect.createSample(["X"], [0, 1, 2]);
//   sample.push(values);                       // Float64Array: replicate, time, variable
//   const errors = efect.test(sample);         // the test for reproducibility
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
 * @typedef {{sampling?: SamplingOptions, threshold?: number, deviations?: number, initial_size?: number, growth?: number, max_size?: number, sig_figs?: number}} ModelerOptions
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
    /** The power law `a n^b` of the statistic over the sizes, with three sizes at least. */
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
   * The test of a curator: whether `sample`, of twice the reported sample size at least,
   * reproduces `report`.
   *
   * @param {object} report the JSON of an EFECT report
   * @param {Sample} sample
   * @param {{sampling?: SamplingOptions, alpha?: number}} [options]
   * @returns {Comparison}
   */
  compare(report, sample, options = {}) {
    return this.request({ op: "compare", report, sample: sample.handle, options });
  }

  /**
   * Checks an EFECT report and gives its summary; throws for a report which is not valid.
   *
   * @param {object} report
   */
  validateReport(report) {
    return this.request({ op: "report_validate", report });
  }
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
