// The two workflows of EFECT over the workers: a modeler grows a sample until it is
// reproducible and reports it, a curator tests whether an own sample reproduces a report.
//
//   page -> SimPool (N workers, sbmlsim-core)  -> values of replicates (transferred)
//        -> EfectClient (1 worker, efect.wasm) -> tests, report, statistics for the plots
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
  type SampleHandle,
  type SizeTest,
  type Summary,
} from "./efect";
import type { CompiledModel, CompileAnswer } from "./messages";
import { SimPool } from "./pool";
import { type Setup, buildRequest } from "./request";
import { Rpc } from "./rpc";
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
    const { wasm, description } = await this.rpc.call<{ id: number } & CompiledModel>({ sbml });
    return { wasm, description };
  }
}

/** Where a run is. */
export interface Progress {
  phase: "loading" | "simulating" | "testing" | "finishing";
  /** The size the sample grows to, or is tested at. */
  size: number;
  /** The replicates simulated so far. */
  simulated: number;
  tests: SizeTest[];
  powerLaw: PowerLaw | null;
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
}

export interface CuratorResult {
  comparison: Comparison;
  /** The index of the time and of the variable of the largest distance of the ECFs. */
  worst: { time: number; variable: number };
  /** The ECF of the own sample at the worst cell, on the domain of the report. */
  own: Ecf;
  size: number;
  seconds: number;
}

/** What a curator tests: replicates of a model, or the sample of another simulator. */
export type CuratorSource =
  | { kind: "model"; model: CompiledModel; method: Setup["method"]; seed: number }
  | { kind: "csv"; csv: string };

async function view(efect: EfectClient, sample: SampleHandle): Promise<SampleView> {
  const summary = await efect.summary(sample, QUANTILES);
  const { count, values } = await efect.trajectories(sample, TRAJECTORIES);
  return { summary, trajectories: values, trajectoryCount: count };
}

/** A run and what it leaves: the sample in its worker, for the ECFs and the downloads. */
abstract class Run {
  protected efect: EfectClient;
  protected pool: SimPool | undefined;
  protected sample: SampleHandle | undefined;

  constructor(protected readonly workers: Workers) {
    this.efect = new EfectClient(workers.efect());
  }

  /** Stops the workers of the run. What is under way fails as `Cancelled`. */
  cancel(): void {
    this.pool?.terminate();
    this.efect.terminate();
  }

  /** The sample as comma separated values. */
  csv(): Promise<string> {
    return this.efect.csv(this.need());
  }

  protected need(): SampleHandle {
    if (this.sample === undefined) {
      throw new Error("the run has no sample");
    }
    return this.sample;
  }

  /** The pool is only needed while the sample grows. */
  protected release(): void {
    this.pool?.terminate();
    this.pool = undefined;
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
    const state: Progress = { phase: "loading", size: 0, simulated: 0, tests: [], powerLaw: null };
    const tell = (change: Partial<Progress>) => progress({ ...Object.assign(state, change) });
    tell({});

    this.pool = new SimPool(this.workers.sim, this.workers.cores);
    const sample = await this.efect.createSample(setup.variables, setup.times);
    this.sample = sample;
    const [workflow] = await Promise.all([
      this.efect.createModeler(options),
      this.pool.load(model, request),
    ]);

    let next = workflow.next_size;
    let accepted = false;
    while (next !== null) {
      const before = sample.size;
      tell({ phase: "simulating", size: next });
      const values = await this.pool.simulate(before, next - before, (done) =>
        tell({ simulated: before + done }),
      );
      await this.efect.push(sample, values, options.sig_figs);
      tell({ phase: "testing", simulated: sample.size });
      const step = await this.efect.modelerTest(workflow.modeler, sample);
      tell({ tests: step.tests, powerLaw: step.power_law });
      next = step.next_size;
      accepted = step.accepted;
    }
    this.release();
    tell({ phase: "finishing" });
    const report = accepted ? await this.efect.modelerReport(workflow.modeler, sample) : null;
    const plots = await view(this.efect, sample);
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
    };
  }

  /** The ECF of a cell of the sample: of its first `size` replicates, or of all. */
  ecf(
    time: number,
    variable: number,
    options: { count?: number; periods?: number; size?: number },
  ): Promise<Ecf> {
    return this.efect.ecf(this.need(), time, variable, options);
  }
}

/** The index of a value in a list, the first for a value which is not in it. */
function indexOf<T>(values: T[], value: T): number {
  return Math.max(0, values.indexOf(value));
}

export class CuratorRun extends Run {
  /** Checks a report; fails with the reason of the module for one which is not valid. */
  validate(report: unknown): Promise<ReportSummary> {
    return this.efect.validateReport(report);
  }

  async run(
    report: EfectReport,
    source: CuratorSource,
    progress: (progress: Progress) => void,
  ): Promise<CuratorResult> {
    const started = performance.now();
    // twice the reported sample size: the size of the sample the report was accepted with
    const size = 2 * report.sampleSize;
    const state: Progress = { phase: "loading", size, simulated: 0, tests: [], powerLaw: null };
    const tell = (change: Partial<Progress>) => progress({ ...Object.assign(state, change) });
    tell({});

    let sample: SampleHandle;
    if (source.kind === "csv") {
      sample = await this.efect.sampleFromCsv(source.csv);
      tell({ simulated: sample.size });
    } else {
      const setup: Setup = {
        method: source.method,
        variables: report.variableNames,
        times: report.simulationTimes,
        seed: source.seed,
      };
      this.pool = new SimPool(this.workers.sim, this.workers.cores);
      sample = await this.efect.createSample(setup.variables, setup.times);
      await this.pool.load(source.model, buildRequest(setup));
      tell({ phase: "simulating" });
      const values = await this.pool.simulate(0, size, (done) => tell({ simulated: done }));
      this.release();
      await this.efect.push(sample, values, report.numberOfSigFigs);
    }
    this.sample = sample;
    tell({ phase: "testing", simulated: sample.size });
    const comparison = await this.efect.compare(report, sample);
    tell({ phase: "finishing" });
    const worst = {
      time: indexOf(report.simulationTimes, comparison.time),
      variable: indexOf(report.variableNames, comparison.variable),
    };
    const own = await this.ecf(report, worst.time, worst.variable);
    return {
      comparison,
      worst,
      own,
      size: sample.size,
      seconds: (performance.now() - started) / 1000,
    };
  }

  /** The ECF of the own sample at a cell, evaluated as the report evaluates its own. */
  ecf(report: EfectReport, time: number, variable: number): Promise<Ecf> {
    const reported = reportedEcf(report, time, variable);
    return this.efect.ecf(this.need(), time, variable, {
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
