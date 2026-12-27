// The two workflows of EFECT over the workers: a modeler grows a sample until it is
// reproducible and reports it, a curator tests whether an own sample reproduces a report.
//
//   page -> SimPool (N workers, sbmlsim-core)  -> values of replicates, by part of the times
//        -> Analysis (K workers, efect.wasm)   -> tests, report, statistics for the plots
//
// A run owns its workers. Cancelling terminates them, which is the one way to stop a
// simulation or a test which is under way; the next run starts new ones.

import {
  type Comparison,
  type Ecf,
  EfectClient,
  type EfectReport,
  type ModelerOptions,
  type PowerLaw,
  type ReportSummary,
  type SizeTest,
  type Summary,
} from "./efect";
import { Analysis } from "./analysis";
import type { CompiledModel, CompileAnswer } from "./messages";
import { Meter, type Metrics } from "./metrics";
import { splitCsv } from "./parts";
import { SimPool } from "./pool";
import { type Setup, buildRequest, isStochastic } from "./request";
import { Cancelled, Rpc } from "./rpc";
import type { Workers } from "./workers";

/** The quantiles of the bands of the plot of the trajectories, the median in the middle. */
export const QUANTILES = [0.05, 0.25, 0.5, 0.75, 0.95];

/** The sample trajectories a plot draws over its bands. */
export const TRAJECTORIES = 8;

/** Compiles documents in a worker which is kept, so the compiler loads once. */
export class ModelCompiler {
  private rpc: Rpc<CompileAnswer> | undefined;

  constructor(private readonly workers: Workers) {}

  async compile(sbml: string): Promise<CompiledModel> {
    this.rpc ??= new Rpc<CompileAnswer>(this.workers.compile());
    const started = performance.now();
    const { wasm, description } = await this.rpc.call<
      { id: number } & Pick<CompiledModel, "wasm" | "description">
    >({ sbml });
    return { wasm, description, seconds: (performance.now() - started) / 1000 };
  }
}

/** Where a run is. */
export interface Progress {
  phase: "loading" | "simulating" | "testing" | "finishing";
  /** The size the sample grows to, or is tested at. */
  size: number;
  /** The replicates simulated so far. */
  simulated: number;
  /** The evaluations of the EFECT error of the test under way. */
  evaluations: number;
  tests: SizeTest[];
  powerLaw: PowerLaw | null;
  /** The work and the time of the run so far. */
  metrics: Metrics;
}

/** What a plot of a sample needs. */
export interface SampleView {
  summary: Summary;
  trajectories: number[];
  trajectoryCount: number;
}

export interface ModelerResult extends SampleView {
  setup: Setup;
  tests: SizeTest[];
  powerLaw: PowerLaw | null;
  accepted: boolean;
  /** The report of an accepted sample. */
  report: EfectReport | null;
  threshold: number;
  deviations: number;
  seconds: number;
  /** The work and the time of the run. */
  metrics: Metrics;
}

export interface CuratorResult {
  comparison: Comparison;
  /** The index of the time and of the variable of the largest distance of the ECFs. */
  worst: { time: number; variable: number };
  /** The ECF of the own sample at the worst cell, on the domain of the report. */
  own: Ecf;
  size: number;
  seconds: number;
  /** The work and the time of the run. */
  metrics: Metrics;
}

/** What a curator tests: replicates of a model, or the sample of another simulator. */
export type CuratorSource =
  | {
      kind: "model";
      model: CompiledModel;
      method: Setup["method"];
      negativePropensity: Setup["negativePropensity"];
      systemSize: Setup["systemSize"];
      seed: number;
    }
  | { kind: "csv"; csv: string };

/** Checks a report in a worker of its own; fails with the reason of the module. */
export async function validateReport(workers: Workers, report: unknown): Promise<ReportSummary> {
  const client = new EfectClient(workers.efect());
  try {
    return await client.validateReport(report);
  } finally {
    client.terminate();
  }
}

/** A run and what it leaves: the sample in the workers, for the ECFs and the downloads. */
abstract class Run {
  protected analysis: Analysis | undefined;
  protected pool: SimPool | undefined;
  private cancelled = false;

  constructor(protected readonly workers: Workers) {}

  /** Stops the workers of the run. What is under way fails as `Cancelled`. */
  cancel(): void {
    this.cancelled = true;
    this.pool?.terminate();
    this.analysis?.terminate();
  }

  /** The sample as comma separated values. */
  csv(): Promise<string> {
    return this.need().csv();
  }

  /** The workers of the analysis of a sample of `times` times. */
  protected analyse(times: number): Analysis {
    if (this.cancelled) {
      throw new Cancelled();
    }
    this.analysis = new Analysis(this.workers.efect, times, this.workers.analysisCores);
    return this.analysis;
  }

  protected need(): Analysis {
    if (this.analysis === undefined) {
      throw new Error("the run has no sample");
    }
    return this.analysis;
  }

  /** The pool is only needed while the sample grows. */
  protected release(): void {
    this.pool?.terminate();
    this.pool = undefined;
  }

  protected async view(): Promise<SampleView> {
    const analysis = this.need();
    const [summary, { count, values }] = await Promise.all([
      analysis.summary(QUANTILES),
      analysis.trajectories(TRAJECTORIES),
    ]);
    return { summary, trajectories: values, trajectoryCount: count };
  }
}

export class ModelerRun extends Run {
  async run(
    model: CompiledModel,
    setup: Setup,
    options: ModelerOptions,
    progress: (progress: Progress) => void,
  ): Promise<ModelerResult> {
    const started = performance.now();
    const request = buildRequest(setup);
    const analysis = this.analyse(setup.times.length);
    const pool = new SimPool(this.workers.sim, this.workers.cores);
    this.pool = pool;
    const meter = new Meter({
      compile: model.seconds,
      workers: pool.size,
      analysisWorkers: analysis.ranges.length,
      cells: setup.times.length * setup.variables.length,
      stochastic: isStochastic(request),
    });
    meter.enter("load");
    const state: Progress = {
      phase: "loading",
      size: 0,
      simulated: 0,
      evaluations: 0,
      tests: [],
      powerLaw: null,
      metrics: meter.read(),
    };
    const tell = (change: Partial<Progress>) =>
      progress({ ...Object.assign(state, change, { metrics: meter.read() }) });
    tell({});

    const [workflow] = await Promise.all([
      analysis.createModeler(options),
      analysis.create(setup.variables, setup.times),
      pool.load(model, request, analysis.ranges),
    ]);
    const sampling = options.sampling ?? {};

    let next = workflow.next_size;
    let accepted = false;
    let last: SizeTest | undefined;
    while (next !== null) {
      const before = analysis.size;
      meter.enter("simulation");
      tell({ phase: "simulating", size: next });
      const values = await pool.simulate(before, next - before, (done) => {
        meter.count(before + done, pool.firings);
        tell({ simulated: before + done });
      });
      meter.enter("analysis");
      await analysis.push(values, options.sig_figs);
      tell({ phase: "testing", simulated: analysis.size, evaluations: 0 });
      const step = await analysis.test(workflow.modeler, sampling, (evaluations) =>
        tell({ evaluations }),
      );
      tell({ tests: step.tests, powerLaw: step.power_law });
      next = step.next_size;
      accepted = step.accepted;
      last = step.test;
    }
    this.release();
    tell({ phase: "finishing" });
    const report =
      accepted && last !== undefined
        ? await analysis.report(last, {
            ...(options.sampling?.ecf === undefined ? {} : { ecf: options.sampling.ecf }),
            sigFigs: options.sig_figs ?? 6,
          })
        : null;
    const plots = await this.view();
    meter.stop();
    return {
      ...plots,
      setup,
      tests: state.tests,
      powerLaw: state.powerLaw,
      accepted,
      report,
      threshold: options.threshold ?? 0.075,
      deviations: options.deviations ?? 3,
      seconds: (performance.now() - started) / 1000,
      metrics: meter.read(),
    };
  }

  /** The ECF of a cell of the sample: of its first `size` replicates, or of all. */
  ecf(
    time: number,
    variable: number,
    options: { count?: number; periods?: number; size?: number },
  ): Promise<Ecf> {
    return this.need().ecf(time, variable, options);
  }
}

/** The index of a value in a list, the first for a value which is not in it. */
function indexOf<T>(values: T[], value: T): number {
  return Math.max(0, values.indexOf(value));
}

export class CuratorRun extends Run {
  async run(
    report: EfectReport,
    source: CuratorSource,
    progress: (progress: Progress) => void,
  ): Promise<CuratorResult> {
    const started = performance.now();
    // twice the reported sample size: the size of the sample the report was accepted with
    const size = 2 * report.sampleSize;
    const times = report.simulationTimes.length;
    const cells = times * report.variableNames.length;
    // the meter of the run, which is known once its workers are
    let meter: Meter | undefined;
    const state: Omit<Progress, "metrics"> = {
      phase: "loading",
      size,
      simulated: 0,
      evaluations: 0,
      tests: [],
      powerLaw: null,
    };
    const tell = (change: Partial<Progress>) => {
      Object.assign(state, change);
      if (meter !== undefined) {
        progress({ ...state, metrics: meter.read() });
      }
    };

    let analysis: Analysis;
    if (source.kind === "csv") {
      // A sample of the times of the report is cut into parts. Any other one goes to one
      // worker whole, where the module says what is wrong with it.
      analysis = this.analyse(times);
      let parts = splitCsv(source.csv, times, analysis.ranges);
      if (parts === null) {
        analysis.terminate();
        analysis = this.analyse(1);
        parts = [source.csv];
      }
      // the sample of another simulator: nothing is compiled, loaded or simulated here
      meter = new Meter({
        compile: null,
        workers: 0,
        analysisWorkers: analysis.ranges.length,
        cells,
        stochastic: false,
      });
      meter.enter("analysis");
      tell({});
      await analysis.fromCsv(parts);
      meter.count(analysis.size);
    } else {
      const setup: Setup = {
        method: source.method,
        negativePropensity: source.negativePropensity,
        systemSize: source.systemSize,
        variables: report.variableNames,
        times: report.simulationTimes,
        seed: source.seed,
      };
      const request = buildRequest(setup);
      analysis = this.analyse(times);
      const pool = new SimPool(this.workers.sim, this.workers.cores);
      this.pool = pool;
      const measured = new Meter({
        compile: source.model.seconds,
        workers: pool.size,
        analysisWorkers: analysis.ranges.length,
        cells,
        stochastic: isStochastic(request),
      });
      meter = measured;
      measured.enter("load");
      tell({});
      await Promise.all([
        analysis.create(setup.variables, setup.times),
        pool.load(source.model, request, analysis.ranges),
      ]);
      measured.enter("simulation");
      tell({ phase: "simulating" });
      const values = await pool.simulate(0, size, (done) => {
        measured.count(done, pool.firings);
        tell({ simulated: done });
      });
      measured.enter("analysis");
      this.release();
      // the module rounds the sample to the significant figures of the report
      await analysis.push(values);
    }
    tell({ phase: "testing", simulated: analysis.size });
    const comparison = await analysis.compare(report, (evaluations) => tell({ evaluations }));
    tell({ phase: "finishing" });
    const worst = {
      time: indexOf(report.simulationTimes, comparison.time),
      variable: indexOf(report.variableNames, comparison.variable),
    };
    const own = await this.ecf(report, worst.time, worst.variable);
    meter.stop();
    return {
      comparison,
      worst,
      own,
      size: analysis.size,
      seconds: (performance.now() - started) / 1000,
      metrics: meter.read(),
    };
  }

  /** The ECF of the own sample at a cell, evaluated as the report evaluates its own. */
  ecf(report: EfectReport, time: number, variable: number): Promise<Ecf> {
    const reported = reportedEcf(report, time, variable);
    return this.need().ecf(time, variable, {
      count: report.ecfNumberOfEvaluations,
      finalValue: reported.final_value,
    });
  }
}

/**
 * The ECF a report holds for the time and the variable of the indices given.
 *
 * A report names its times by their text as Python prints a double (`"1.0"`, `"1e-05"`),
 * which JavaScript prints otherwise, so a time is found by the number its text reads as.
 */
export function reportedEcf(report: EfectReport, time: number, variable: number): Ecf {
  const wanted = report.simulationTimes[time];
  const name = report.variableNames[variable];
  const key = Object.keys(report.ecfEvaluations).find((text) => Number(text) === wanted);
  const values =
    key === undefined || name === undefined ? undefined : report.ecfEvaluations[key]?.[name];
  const final =
    key === undefined || name === undefined
      ? undefined
      : report.ecfFinalTransformVarVals[key]?.[name];
  if (values === undefined || final === undefined) {
    throw new Error(`The report has no ECF of ${name ?? "the variable"} at the time ${wanted}.`);
  }
  return { final_value: final, values };
}
