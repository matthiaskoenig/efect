// The analysis as the page calls it: the operations of the efect module
// (`crates/wasm/src/lib.rs`) over the worker which holds it.

import type { EfectAnswer } from "./messages";
import { Rpc, type WorkerLike } from "./rpc";

/** The test for reproducibility of one size of a sample. */
export interface SizeTest {
  size: number;
  mean: number;
  stdev: number;
  evaluations: number;
  /** The mean plus the standard deviations of the EFECT error, which the threshold bounds. */
  statistic: number;
  accepted: boolean;
}

/** The power law `a n^b` of the statistic over the sizes. */
export interface PowerLaw {
  a: number;
  b: number;
}

/** The state of the workflow of a modeler. */
export interface ModelerState {
  tests: SizeTest[];
  next_size: number | null;
  accepted: boolean;
  power_law: PowerLaw | null;
}

/** How samples are compared: by ECFs, by distribution functions, or by projections. */
export type TestName = "efect" | "ks" | "joint";

/** The sizes a workflow of the test `efect` tests: a pilot and its prediction, or doubling. */
export type Schedule = "pilot" | "doubling";

/** The options of the workflow of a modeler; what is absent is the default of the module. */
export interface ModelerOptions {
  sampling?: { ecf?: { count?: number; periods?: number } };
  threshold?: number;
  deviations?: number;
  schedule?: Schedule;
  pilot_size?: number;
  initial_size?: number;
  max_size?: number;
  sig_figs?: number;
}

/** The options of the tests `ks` and `joint`; what is absent is the default of the module. */
export interface DistributionOptions {
  /** The largest difference of two distribution functions, a probability. */
  tolerance?: number;
  alpha?: number;
  /** The largest number of knots of a distribution function of a report. */
  knots?: number;
  sig_figs?: number;
  /** The directions, the calibration replicates and the seed of the test `joint`. */
  directions?: number;
  calibration?: number;
  seed?: number;
}

/**
 * An empirical distribution function: ascending values and for each the number of values
 * of the sample above the value before and up to it.
 */
export interface Edf {
  values: number[];
  counts: number[];
  /** Whether the values are all distinct values of the sample, and no quantiles of it. */
  exact: boolean;
}

/** A cell of the sample of a modeler: its distribution function and the statistic of its halves. */
export interface Cell {
  edf: Edf;
  halves: number;
}

/** The statistic of Kolmogorov and Smirnov of a reported function and a sample. */
export interface KsStatistic {
  lower: number;
  upper: number;
}

/** The check of a modeler: the first half of the replicates against the second. */
export interface Halves {
  statistic: number;
  time?: number;
  variable?: string;
  direction?: number;
  /** The smallest adjusted p-value of the hypotheses. */
  pValue: number;
  energy?: number;
}

/** A report of the test `ks`: the distribution function of every cell. */
export interface KsReport {
  test: "ks";
  version: number;
  variableNames: string[];
  simulationTimes: number[];
  sampleSize: number;
  numberOfSigFigs: number;
  tolerance: number;
  alpha: number;
  knots: number;
  resolution: number;
  halves: Halves;
  /** By time and, within a time, by variable. */
  distributions: Edf[];
}

/** A report of the test `joint`: the distribution functions of projections of replicates. */
export interface JointReport {
  test: "joint";
  version: number;
  variableNames: string[];
  simulationTimes: number[];
  sampleSize: number;
  calibrationSize: number;
  numberOfSigFigs: number;
  tolerance: number;
  alpha: number;
  knots: number;
  resolution: number;
  directions: number;
  seed: number;
  means: number[];
  stdevs: number[];
  halves: Halves;
  /** By direction. */
  projections: Edf[];
  /** Of the cells without variance, in their order. */
  constants: Edf[];
}

/** The projection of the test `joint`: its directions and the constants of every cell. */
export interface Projector {
  directions: number;
  seed: number;
  variables: number;
  means: number[];
  stdevs: number[];
}

/** What the module says of a projection. */
export interface ProjectorPlan {
  projector: Projector;
  /** The cells with a variance, which are projected. */
  dimension: number;
  hypotheses: number;
  /** The indices of the cells without variance. */
  constants: number[];
  sample_size: number;
}

/** An EFECT report, the JSON of libSSR. */
export interface EfectReport {
  level: number;
  version: number;
  variableNames: string[];
  simulationTimes: number[];
  sampleSize: number;
  /** By the text of a time and the name of a variable: real and imaginary parts, interleaved. */
  ecfEvaluations: Record<string, Record<string, number[]>>;
  ecfFinalTransformVarVals: Record<string, Record<string, number>>;
  ecfNumberOfEvaluations: number;
  errorMetricMean: number;
  errorMetricStDev: number;
  numberOfSigFigs: number;
}

/** A report of any test. A report of the test `efect`, the JSON of libSSR, names no test. */
export type AnyReport = EfectReport | KsReport | JointReport;

/** The test of a report. */
export function reportTest(report: AnyReport): TestName {
  return "test" in report ? report.test : "efect";
}

/** The replicates the curator of a report simulates. */
export function curatorSize(test: TestName, sampleSize: number): number {
  // the report of the test `efect` holds a half of the sample it was accepted with
  return test === "efect" ? 2 * sampleSize : sampleSize;
}

interface SummaryFrame {
  variables: string[];
  times: number[];
  sample_size: number;
  sig_figs: number;
}

/** The check of a modeler as a summary says it. */
export type HalvesSummary = Halves & { consistent: boolean };

interface DistributionSummary extends SummaryFrame {
  tolerance: number;
  alpha: number;
  knots: number;
  resolution: number;
  hypotheses: number;
  halves: HalvesSummary;
}

/** What the module says of a report it accepts. */
export type ReportSummary =
  | (SummaryFrame & { test: "efect"; ecf_count: number; error_mean: number; error_stdev: number })
  | (DistributionSummary & { test: "ks" })
  | (DistributionSummary & {
      test: "joint";
      calibration_size: number;
      directions: number;
      seed: number;
      dimension: number;
    });

/** The statistics of every cell of a sample, by time and, within a time, by variable. */
export interface Summary {
  size: number;
  variables: string[];
  times: number[];
  mean: number[];
  stdev: number[];
  quantiles: number[][];
}

/** An ECF: real and imaginary parts, interleaved, up to the final transform variable value. */
export interface Ecf {
  final_value: number;
  values: number[];
}

/** The result of the test of a curator of the test `efect`. */
export interface Comparison {
  test: "efect";
  error: number;
  /** The time of the largest distance of the ECFs. */
  time: number;
  variable: string;
  variable_errors: number[];
  p_value: number;
  alpha: number;
  reproduced: boolean;
  reproducibility: { size: number; mean: number; stdev: number; converged: boolean };
}

/** The test of one hypothesis of a comparison: a cell, or a direction of the test `joint`. */
export interface HypothesisTest {
  statistic: number;
  upper: number;
  p_value: number;
  adjusted: number;
}

/** The result of the test of a curator of the test `ks`. */
export interface KsComparison {
  test: "ks";
  /** The largest difference of the distribution functions over the cells. */
  statistic: number;
  upper: number;
  /** The time and the variable of the cell which differs most. */
  time: number;
  variable: string;
  /** The smallest p-value of the cells, adjusted by the procedure of Holm. */
  p_value: number;
  alpha: number;
  reproduced: boolean;
  rejected: number;
  tolerance: number;
  /** The largest difference is within the tolerance for certain, or exceeds it for certain. */
  within_tolerance: boolean;
  exceeds_tolerance: boolean;
  sample_size: number;
  variable_statistics: number[];
  cells: HypothesisTest[];
}

/** The result of the test of a curator of the test `joint`. */
export interface JointComparison {
  test: "joint";
  statistic: number;
  upper: number;
  /** The estimate of the energy distance of the standardized replicates, with its bounds. */
  energy: number;
  energy_low: number;
  energy_high: number;
  /** The hypothesis which differs most: a direction, or a cell without variance. */
  worst: { direction: number | null; time: number | null; variable: string | null };
  p_value: number;
  alpha: number;
  reproduced: boolean;
  rejected: number;
  tolerance: number;
  /** The largest difference is within the tolerance for certain, or exceeds it for certain. */
  within_tolerance: boolean;
  exceeds_tolerance: boolean;
  sample_size: number;
  dimension: number;
  directions: HypothesisTest[];
  energies: number[];
  constants: HypothesisTest[];
  /** The distribution function of the own projections on the direction which differs most. */
  own: Edf | null;
}

/** The result of the test of a curator, of the test of its report. */
export type AnyComparison = Comparison | KsComparison | JointComparison;

/** The state of a sampling of the test for reproducibility. */
export interface SamplerState {
  /** The increment to evaluate next, `null` once the sampling ended. */
  next: number | null;
  evaluations: number;
  change: number | null;
}

/** The sampling of the EFECT error of a test; what is absent is the default of the module. */
export type Sampling = Record<string, unknown>;

/** The distance of a random half of the sample of a curator to a report, or of their parts. */
export interface Distance {
  error: number;
  time: number;
  variable: string;
  variable_errors: number[];
}

export interface About {
  version: string;
  efect_level: number;
  efect_version: number;
}

/** A sample in the module. */
export interface SampleHandle {
  sample: number;
  variables: string[];
  times: number[];
  size: number;
}

export class EfectClient {
  private readonly rpc: Rpc<EfectAnswer>;

  constructor(worker: WorkerLike) {
    this.rpc = new Rpc<EfectAnswer>(worker);
  }

  private async request<T>(request: Record<string, unknown>, data?: Float64Array): Promise<T> {
    const answer = await this.rpc.call<{ id: number; ok: unknown }>(
      { request, data },
      data === undefined ? [] : [data.buffer],
    );
    return answer.ok as T;
  }

  about(): Promise<About> {
    return this.request({ op: "about" });
  }

  async createSample(variables: string[], times: number[]): Promise<SampleHandle> {
    const { sample } = await this.request<{ sample: number }>({
      op: "sample_create",
      variables,
      times,
    });
    return { sample, variables: [...variables], times: [...times], size: 0 };
  }

  /** A sample of comma separated values with the header `replicate,time,<variables>`. */
  sampleFromCsv(csv: string): Promise<SampleHandle> {
    return this.request({ op: "sample_from_csv", csv });
  }

  /** Appends replicates, whose buffer moves to the worker. Gives the size of the sample. */
  async push(sample: SampleHandle, values: Float64Array, sigFigs?: number): Promise<number> {
    const request: Record<string, unknown> = { op: "sample_push", sample: sample.sample };
    if (sigFigs !== undefined) {
      request.sig_figs = sigFigs;
    }
    sample.size = (await this.request<{ size: number }>(request, values)).size;
    return sample.size;
  }

  summary(sample: SampleHandle, quantiles: number[]): Promise<Summary> {
    return this.request({ op: "sample_summary", sample: sample.sample, quantiles });
  }

  /** The values of the first replicates, by replicate, time and variable. */
  trajectories(sample: SampleHandle, count: number): Promise<{ count: number; values: number[] }> {
    return this.request({ op: "sample_trajectories", sample: sample.sample, count });
  }

  ecf(
    sample: SampleHandle,
    time: number,
    variable: number,
    options: { count?: number; periods?: number; finalValue?: number; size?: number } = {},
  ): Promise<Ecf> {
    const request: Record<string, unknown> = {
      op: "ecf",
      sample: sample.sample,
      time,
      variable,
      options: {
        ...(options.count === undefined ? {} : { count: options.count }),
        ...(options.periods === undefined ? {} : { periods: options.periods }),
      },
    };
    if (options.finalValue !== undefined) {
      request.final_value = options.finalValue;
    }
    if (options.size !== undefined) {
      request.size = options.size;
    }
    return this.request(request);
  }

  async csv(sample: SampleHandle): Promise<string> {
    return (await this.request<{ csv: string }>({ op: "sample_csv", sample: sample.sample })).csv;
  }

  dropSample(sample: SampleHandle): Promise<unknown> {
    return this.request({ op: "sample_drop", sample: sample.sample });
  }

  createModeler(options: ModelerOptions): Promise<ModelerState & { modeler: number }> {
    return this.request({ op: "modeler_create", options });
  }

  modelerTest(modeler: number, sample: SampleHandle): Promise<ModelerState & { test: SizeTest }> {
    return this.request({ op: "modeler_test", modeler, sample: sample.sample });
  }

  async modelerReport(modeler: number, sample: SampleHandle): Promise<EfectReport> {
    const answer = await this.request<{ report: EfectReport }>({
      op: "modeler_report",
      modeler,
      sample: sample.sample,
    });
    return answer.report;
  }

  dropModeler(modeler: number): Promise<unknown> {
    return this.request({ op: "modeler_drop", modeler });
  }

  // A sample in parts: every part is a sample of the same replicates with a part of the
  // times, in a worker of its own (`analysis.ts`).

  /** The evaluations of one increment of the test for reproducibility of a sample or a part. */
  async testIncrement(
    sample: SampleHandle,
    sampling: Sampling,
    increment: number,
  ): Promise<number[]> {
    const answer = await this.request<{ errors: number[] }>({
      op: "test_increment",
      sample: sample.sample,
      sampling,
      increment,
    });
    return answer.errors;
  }

  createSampler(size: number, sampling: Sampling): Promise<SamplerState & { sampler: number }> {
    return this.request({ op: "sampler_create", size, sampling });
  }

  /** Takes the evaluations of the next increment, whose buffer moves to the worker. */
  pushSampler(sampler: number, errors: Float64Array): Promise<SamplerState> {
    return this.request({ op: "sampler_push", sampler }, errors);
  }

  /** Takes a sampling as the test of the next size of a workflow. */
  modelerRecord(modeler: number, sampler: number): Promise<ModelerState & { test: SizeTest }> {
    return this.request({ op: "modeler_record", modeler, sampler });
  }

  /** The report of the first half of a sample or of a part of one. */
  async reportOfSample(
    sample: SampleHandle,
    test: { mean: number; stdev: number },
    options: { ecf?: { count?: number; periods?: number }; sigFigs: number },
  ): Promise<EfectReport> {
    const answer = await this.request<{ report: EfectReport }>({
      op: "report_of_sample",
      sample: sample.sample,
      options: options.ecf ?? {},
      error_mean: test.mean,
      error_stdev: test.stdev,
      sig_figs: options.sigFigs,
    });
    return answer.report;
  }

  /** The part of a report of the test `efect` or `ks` at the times from `from` to before `to`. */
  async reportPart<R extends EfectReport | KsReport>(
    report: R,
    from: number,
    to: number,
  ): Promise<R> {
    return (await this.request<{ report: R }>({ op: "report_part", report, from, to })).report;
  }

  async mergeReports(reports: EfectReport[]): Promise<EfectReport> {
    return (await this.request<{ report: EfectReport }>({ op: "report_merge", reports })).report;
  }

  curatorSampling(report: EfectReport): Promise<Sampling> {
    return this.request({ op: "curator_sampling", report, options: {} });
  }

  /**
   * The sample of a curator as the test takes it: a new sample of the times of the report.
   * A report of the test `joint` has no parts: `range` names the times a part is at.
   */
  async curatorPrepare(
    report: AnyReport,
    sample: SampleHandle,
    range?: { from: number; to: number },
  ): Promise<SampleHandle> {
    const answer = await this.request<{ sample: number; size: number; times: number[] }>({
      op: "curator_prepare",
      report,
      sample: sample.sample,
      ...(range ?? {}),
    });
    return {
      sample: answer.sample,
      variables: report.variableNames,
      times: answer.times,
      size: answer.size,
    };
  }

  curatorDistance(report: EfectReport, sample: SampleHandle): Promise<Distance> {
    return this.request({ op: "curator_distance", report, sample: sample.sample });
  }

  curatorDecide(distances: Distance[], sampler: number): Promise<Comparison> {
    return this.request({ op: "curator_decide", distances, sampler });
  }

  validateReport(report: unknown): Promise<ReportSummary> {
    return this.request({ op: "report_validate", report });
  }

  compare(report: AnyReport, sample: SampleHandle): Promise<AnyComparison> {
    return this.request({ op: "compare", report, sample: sample.sample, options: {} });
  }

  // The tests `ks` and `joint`, which compare empirical distribution functions.

  /** The sample size at which `hypotheses` distribution functions stay within the tolerance. */
  async sampleSize(hypotheses: number, options: DistributionOptions): Promise<number> {
    const answer = await this.request<{ sample_size: number }>({
      op: "sample_size",
      hypotheses,
      ...(options.tolerance === undefined ? {} : { tolerance: options.tolerance }),
      ...(options.alpha === undefined ? {} : { alpha: options.alpha }),
    });
    return answer.sample_size;
  }

  /** The distribution function of values, whose buffer moves to the worker. */
  edf(values: Float64Array, knots: number): Promise<Edf> {
    return this.request({ op: "edf", knots }, values);
  }

  /** The distribution function of a cell of a sample, of the replicates of a range. */
  sampleEdf(
    sample: SampleHandle,
    time: number,
    variable: number,
    options: { knots: number; from?: number; to?: number },
  ): Promise<Edf> {
    return this.request({ op: "sample_edf", sample: sample.sample, time, variable, ...options });
  }

  /** The cells of a sample or of a part of one, for a report of the test `ks`. */
  async ksCells(sample: SampleHandle, knots: number | undefined): Promise<Cell[]> {
    const request = {
      op: "ks_cells",
      sample: sample.sample,
      ...(knots === undefined ? {} : { knots }),
    };
    return (await this.request<{ cells: Cell[] }>(request)).cells;
  }

  /** The report of the test `ks` from the cells of all parts, in the order of their times. */
  async ksReport(
    frame: { variables: string[]; times: number[]; size: number },
    cells: Cell[],
    options: DistributionOptions,
  ): Promise<KsReport> {
    const request = { op: "ks_report", ...frame, cells, options };
    return (await this.request<{ report: KsReport }>(request)).report;
  }

  async ksDistances(report: KsReport, sample: SampleHandle): Promise<KsStatistic[]> {
    const request = { op: "ks_distances", report, sample: sample.sample };
    return (await this.request<{ statistics: KsStatistic[] }>(request)).statistics;
  }

  ksDecide(report: KsReport, statistics: KsStatistic[]): Promise<KsComparison> {
    return this.request({ op: "ks_decide", report, statistics });
  }

  /** The mean and the standard deviation of every cell of a sample or of a part of one. */
  calibrate(sample: SampleHandle): Promise<{ means: number[]; stdevs: number[] }> {
    return this.request({ op: "joint_calibrate", sample: sample.sample });
  }

  jointProjector(
    variables: number,
    constants: { means: number[]; stdevs: number[] },
    options: DistributionOptions,
  ): Promise<ProjectorPlan> {
    return this.request({ op: "joint_projector", variables, ...constants, options });
  }

  /** The projections of a part of a sample at the times from `firstTime` on, by direction. */
  async project(sample: SampleHandle, projector: Projector, firstTime: number): Promise<number[]> {
    const request = {
      op: "joint_project",
      projector,
      sample: sample.sample,
      first_time: firstTime,
    };
    return (await this.request<{ projections: number[] }>(request)).projections;
  }

  /** The cells without variance of a part of a sample at the times from `firstTime` on. */
  async constantCells(
    sample: SampleHandle,
    projector: Projector,
    firstTime: number,
    knots: number | undefined,
  ): Promise<Cell[]> {
    const request = {
      op: "joint_constant_cells",
      projector,
      sample: sample.sample,
      first_time: firstTime,
      ...(knots === undefined ? {} : { knots }),
    };
    return (await this.request<{ cells: Cell[] }>(request)).cells;
  }

  /** The report of the test `joint` from the projections of the sample and its other cells. */
  async jointReport(
    frame: { variables: string[]; times: number[]; calibration_size: number },
    projector: Projector,
    projections: Float64Array,
    cells: Cell[],
    options: DistributionOptions,
  ): Promise<JointReport> {
    const request = { op: "joint_report", ...frame, projector, cells, options };
    return (await this.request<{ report: JointReport }>(request, projections)).report;
  }

  /** The pieces of the test of a curator of a part of a prepared sample. */
  jointDistances(
    report: JointReport,
    sample: SampleHandle,
    firstTime: number,
  ): Promise<{ projections: number[]; statistics: KsStatistic[] }> {
    const request = { op: "joint_distances", report, sample: sample.sample, first_time: firstTime };
    return this.request(request);
  }

  jointDecide(
    report: JointReport,
    projections: Float64Array,
    statistics: KsStatistic[],
  ): Promise<JointComparison> {
    return this.request({ op: "joint_decide", report, statistics }, projections);
  }

  terminate(): void {
    this.rpc.terminate();
  }
}
