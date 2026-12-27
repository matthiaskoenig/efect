// The two workflows over the workers: a modeler simulates a reproducible sample and reports
// it, a curator tests whether an own sample reproduces a report. Samples are compared by one
// of three tests: `efect` (the ECF of every cell), `ks` (the distribution function of every
// cell) and `joint` (the distribution functions of projections of whole replicates).
//
//   page -> SimPool (N workers, sbmlsim-core)  -> values of replicates, by part of the times
//        -> Analysis (K workers, efect.wasm)   -> tests, report, statistics for the plots
//
// A run owns its workers. Cancelling terminates them, which is the one way to stop a
// simulation or a test which is under way; the next run starts new ones.

import {
  type AnyComparison,
  type AnyReport,
  type Comparison,
  type DistributionOptions,
  type Ecf,
  type Edf,
  EfectClient,
  type EfectReport,
  type Halves,
  type JointComparison,
  type JointReport,
  type KsComparison,
  type KsReport,
  type ModelerOptions,
  type PowerLaw,
  type ReportSummary,
  type SizeTest,
  type Summary,
  type TestName,
  curatorSize,
  reportTest,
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

/** The knots of a distribution function a plot draws. */
export const PLOT_KNOTS = 200;

/** What a modeler runs: the test and its options. */
export interface RunOptions {
  test: TestName;
  /** The options of the test `efect`. */
  modeler: ModelerOptions;
  /** The options of the tests `ks` and `joint`. */
  distribution: DistributionOptions;
}

/** Where a run is. */
export interface Progress {
  test: TestName;
  phase: "loading" | "simulating" | "testing" | "finishing";
  /** Whether the replicates simulated are the calibration replicates of the test `joint`. */
  calibration: boolean;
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

/** Two distribution functions to compare, and what they are of. */
export interface EdfPair {
  /** What the functions are of: a variable at a time, or a direction. */
  where: string;
  /** What the values are: a variable, or a projection. */
  axis: string;
  first: Edf;
  second: Edf;
}

/** What a modeler of the tests `ks` and `joint` found. */
export interface DistributionResult {
  sampleSize: number;
  /** The calibration replicates of the test `joint`, 0 for the test `ks`. */
  calibrationSize: number;
  /** The distribution functions a curator tests: cells, or directions and cells. */
  hypotheses: number;
  /** The cells the test `joint` projects. */
  dimension: number | null;
  tolerance: number;
  alpha: number;
  /** The largest step of a compressed distribution function of the report. */
  resolution: number;
  /** The check on the halves of the sample. */
  halves: Halves;
  /** Whether the halves agree: the smallest adjusted p-value is not below the level. */
  consistent: boolean;
  /** The distribution functions of the halves where they differ most. */
  worst: EdfPair;
}

export interface ModelerResult extends SampleView {
  test: TestName;
  setup: Setup;
  /** The tests of the sizes, of the test `efect`. */
  tests: SizeTest[];
  powerLaw: PowerLaw | null;
  accepted: boolean;
  /** The report of an accepted sample. */
  report: AnyReport | null;
  threshold: number;
  deviations: number;
  /** What the tests `ks` and `joint` found. */
  distribution: DistributionResult | null;
  seconds: number;
  /** The work and the time of the run. */
  metrics: Metrics;
}

interface CuratorRunResult {
  size: number;
  seconds: number;
  /** The work and the time of the run. */
  metrics: Metrics;
}

/** The comparison of a curator with what its plot draws. */
type CuratorDetail =
  | {
      test: "efect";
      comparison: Comparison;
      /** The index of the time and of the variable of the largest distance of the ECFs. */
      worst: { time: number; variable: number };
      /** The ECF of the own sample at the worst cell, on the domain of the report. */
      own: Ecf;
    }
  | {
      test: "ks" | "joint";
      comparison: KsComparison | JointComparison;
      /** The reported and the own distribution function where they differ most. */
      worst: EdfPair | null;
    };

export type CuratorResult = CuratorRunResult & CuratorDetail;

/** A variable at a time, as a heading says it. */
function cellName(variable: string, time: number): string {
  return `${variable} at the time ${Number(time.toPrecision(4))}`;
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

  /**
   * A run on `threads` workers: as many simulate, and as many analyse where the sample has
   * a time for each.
   */
  constructor(
    protected readonly workers: Workers,
    protected readonly threads: number,
  ) {}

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
    this.analysis = new Analysis(this.workers.efect, times, this.threads);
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
    options: RunOptions,
    progress: (progress: Progress) => void,
  ): Promise<ModelerResult> {
    const started = performance.now();
    const request = buildRequest(setup);
    const analysis = this.analyse(setup.times.length);
    const pool = new SimPool(this.workers.sim, this.threads);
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
      test: options.test,
      phase: "loading",
      calibration: false,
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
    await Promise.all([
      analysis.create(setup.variables, setup.times),
      pool.load(model, request, analysis.ranges),
    ]);

    /**
     * Simulates the replicates from the index `from` on and appends them to the sample,
     * rounded. `counted` replicates were simulated before them.
     */
    const grow = async (from: number, size: number, counted: number): Promise<void> => {
      meter.enter("simulation");
      tell({ phase: "simulating", size: counted + size, simulated: counted });
      const values = await pool.simulate(from, size, (done) => {
        meter.count(counted + done, pool.firings);
        tell({ simulated: counted + done });
      });
      meter.enter("analysis");
      await analysis.push(values, sigFigs);
      tell({ phase: "testing", calibration: false, simulated: counted + size, evaluations: 0 });
    };
    const sigFigs =
      (options.test === "efect" ? options.modeler.sig_figs : options.distribution.sig_figs) ?? 6;

    let found: Pick<ModelerResult, "tests" | "powerLaw" | "accepted" | "report" | "distribution">;
    if (options.test === "efect") {
      const workflow = await analysis.createModeler(options.modeler);
      const sampling = options.modeler.sampling ?? {};
      let next = workflow.next_size;
      let accepted = false;
      let last: SizeTest | undefined;
      while (next !== null) {
        const before = analysis.size;
        await grow(before, next - before, before);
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
              ...(sampling.ecf === undefined ? {} : { ecf: sampling.ecf }),
              sigFigs,
            })
          : null;
      found = {
        tests: state.tests,
        powerLaw: state.powerLaw,
        accepted,
        report,
        distribution: null,
      };
    } else {
      const distribution =
        options.test === "ks"
          ? await this.ks(analysis, setup, options.distribution, grow)
          : await this.joint(analysis, options.distribution, grow, tell);
      this.release();
      tell({ phase: "finishing" });
      found = { tests: [], powerLaw: null, accepted: true, ...distribution };
    }
    const plots = await this.view();
    meter.stop();
    return {
      ...plots,
      ...found,
      test: options.test,
      setup,
      threshold: options.modeler.threshold ?? 0.075,
      deviations: options.modeler.deviations ?? 3,
      seconds: (performance.now() - started) / 1000,
      metrics: meter.read(),
    };
  }

  /** The test `ks`: a sample of the size of its cells, and the report of its cells. */
  private async ks(
    analysis: Analysis,
    setup: Setup,
    options: DistributionOptions,
    grow: (from: number, size: number, counted: number) => Promise<void>,
  ): Promise<{ report: KsReport; distribution: DistributionResult }> {
    const hypotheses = setup.times.length * setup.variables.length;
    const size = await analysis.sampleSize(hypotheses, options);
    await grow(0, size, 0);
    const report = await analysis.ksReport(options);
    const { halves } = report;
    const time = indexOf(report.simulationTimes, halves.time);
    const variable = indexOf(report.variableNames, halves.variable);
    const half = Math.floor(size / 2);
    const [first, second] = await Promise.all([
      analysis.edf(time, variable, { knots: PLOT_KNOTS, from: 0, to: half }),
      analysis.edf(time, variable, { knots: PLOT_KNOTS, from: half, to: 2 * half }),
    ]);
    const axis = report.variableNames[variable]!;
    return {
      report,
      distribution: {
        ...distributionFacts(report, hypotheses, null),
        worst: { where: cellName(axis, report.simulationTimes[time]!), axis, first, second },
      },
    };
  }

  /**
   * The test `joint`: calibration replicates for the constants of the projection, then a
   * sample of the size of its hypotheses, and the report of its projections.
   */
  private async joint(
    analysis: Analysis,
    options: DistributionOptions,
    grow: (from: number, size: number, counted: number) => Promise<void>,
    tell: (change: Partial<Progress>) => void,
  ): Promise<{ report: JointReport; distribution: DistributionResult }> {
    const calibration = options.calibration ?? 1000;
    tell({ calibration: true });
    await grow(0, calibration, 0);
    const plan = await analysis.calibrate(options);
    const size = plan.sample_size;
    await grow(calibration, size, calibration);
    const { report, projections } = await analysis.jointReport(plan, options);
    const { halves } = report;
    const half = Math.floor(size / 2);
    let worst: EdfPair;
    if (halves.direction !== undefined) {
      const row = projections.subarray(halves.direction * size, (halves.direction + 1) * size);
      const [first, second] = await Promise.all([
        analysis.edfOf(row.slice(0, half), PLOT_KNOTS),
        analysis.edfOf(row.slice(half, 2 * half), PLOT_KNOTS),
      ]);
      worst = { where: `the direction ${halves.direction + 1}`, axis: "Projection", first, second };
    } else {
      // a cell without variance in the calibration replicates, which is tested by itself
      const time = indexOf(report.simulationTimes, halves.time);
      const variable = indexOf(report.variableNames, halves.variable);
      const [first, second] = await Promise.all([
        analysis.edf(time, variable, { knots: PLOT_KNOTS, from: 0, to: half }),
        analysis.edf(time, variable, { knots: PLOT_KNOTS, from: half, to: 2 * half }),
      ]);
      const axis = report.variableNames[variable]!;
      worst = { where: cellName(axis, report.simulationTimes[time]!), axis, first, second };
    }
    return {
      report,
      distribution: { ...distributionFacts(report, plan.hypotheses, plan.dimension), worst },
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
function indexOf<T>(values: T[], value: T | null | undefined): number {
  return value === null || value === undefined ? 0 : Math.max(0, values.indexOf(value));
}

/** What a report of the tests `ks` and `joint` says of its sample. */
function distributionFacts(
  report: KsReport | JointReport,
  hypotheses: number,
  dimension: number | null,
): Omit<DistributionResult, "worst"> {
  return {
    sampleSize: report.sampleSize,
    calibrationSize: report.test === "joint" ? report.calibrationSize : 0,
    hypotheses,
    dimension,
    tolerance: report.tolerance,
    alpha: report.alpha,
    resolution: report.resolution,
    halves: report.halves,
    consistent: report.halves.pValue >= report.alpha,
  };
}

export class CuratorRun extends Run {
  async run(
    report: AnyReport,
    source: CuratorSource,
    progress: (progress: Progress) => void,
  ): Promise<CuratorResult> {
    const started = performance.now();
    const test = reportTest(report);
    const size = curatorSize(test, report.sampleSize);
    const times = report.simulationTimes.length;
    const cells = times * report.variableNames.length;
    // the meter of the run, which is known once its workers are
    let meter: Meter | undefined;
    const state: Omit<Progress, "metrics"> = {
      test,
      phase: "loading",
      calibration: false,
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
      const pool = new SimPool(this.workers.sim, this.threads);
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
    const detail = await this.detail(report, comparison);
    meter.stop();
    return {
      ...detail,
      size: analysis.size,
      seconds: (performance.now() - started) / 1000,
      metrics: meter.read(),
    };
  }

  /** The comparison with what its plot draws: the functions where the samples differ most. */
  private async detail(report: AnyReport, comparison: AnyComparison): Promise<CuratorDetail> {
    if (comparison.test === "efect") {
      const efect = report as EfectReport;
      const worst = {
        time: indexOf(efect.simulationTimes, comparison.time),
        variable: indexOf(efect.variableNames, comparison.variable),
      };
      const own = await this.ecf(efect, worst.time, worst.variable);
      return { test: "efect", comparison, worst, own };
    }
    const analysis = this.need();
    /** The reported function of a cell and the own one, of the knots of the report. */
    const cell = async (time: number, variable: number, reported: Edf): Promise<EdfPair> => {
      const axis = report.variableNames[variable]!;
      return {
        where: cellName(axis, report.simulationTimes[time]!),
        axis,
        first: reported,
        second: await analysis.edf(time, variable, { knots: PLOT_KNOTS }),
      };
    };
    const count = report.variableNames.length;
    if (comparison.test === "ks") {
      const ks = report as KsReport;
      const time = indexOf(ks.simulationTimes, comparison.time);
      const variable = indexOf(ks.variableNames, comparison.variable);
      const worst = await cell(time, variable, ks.distributions[time * count + variable]!);
      return { test: "ks", comparison, worst };
    }
    const joint = report as JointReport;
    const { direction } = comparison.worst;
    if (direction !== null) {
      const reported = joint.projections[direction];
      const worst =
        reported === undefined || comparison.own === null
          ? null
          : {
              where: `the direction ${direction + 1}`,
              axis: "Projection",
              first: reported,
              second: comparison.own,
            };
      return { test: "joint", comparison, worst };
    }
    // a cell without variance in the calibration replicates of the modeler
    const time = indexOf(joint.simulationTimes, comparison.worst.time);
    const variable = indexOf(joint.variableNames, comparison.worst.variable);
    const at = time * count + variable;
    const reported = joint.constants[joint.stdevs.slice(0, at).filter((s) => s === 0).length];
    return {
      test: "joint",
      comparison,
      worst: reported === undefined ? null : await cell(time, variable, reported),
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
