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

/** The options of the workflow of a modeler; what is absent is the default of the module. */
export interface ModelerOptions {
  sampling?: { ecf?: { count?: number; periods?: number } };
  threshold?: number;
  deviations?: number;
  initial_size?: number;
  max_size?: number;
  sig_figs?: number;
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

/** What the module says of a report it accepts. */
export interface ReportSummary {
  variables: string[];
  times: number[];
  sample_size: number;
  ecf_count: number;
  error_mean: number;
  error_stdev: number;
  sig_figs: number;
}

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

/** The result of the test of a curator. */
export interface Comparison {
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

  async reportPart(report: EfectReport, from: number, to: number): Promise<EfectReport> {
    return (await this.request<{ report: EfectReport }>({ op: "report_part", report, from, to }))
      .report;
  }

  async mergeReports(reports: EfectReport[]): Promise<EfectReport> {
    return (await this.request<{ report: EfectReport }>({ op: "report_merge", reports })).report;
  }

  curatorSampling(report: EfectReport): Promise<Sampling> {
    return this.request({ op: "curator_sampling", report, options: {} });
  }

  /** The sample of a curator as the test takes it: a new sample of the times of the report. */
  async curatorPrepare(report: EfectReport, sample: SampleHandle): Promise<SampleHandle> {
    const answer = await this.request<{ sample: number; size: number }>({
      op: "curator_prepare",
      report,
      sample: sample.sample,
    });
    return {
      sample: answer.sample,
      variables: report.variableNames,
      times: report.simulationTimes,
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

  compare(report: EfectReport, sample: SampleHandle): Promise<Comparison> {
    return this.request({ op: "compare", report, sample: sample.sample, options: {} });
  }

  terminate(): void {
    this.rpc.terminate();
  }
}
