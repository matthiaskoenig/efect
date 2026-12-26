// The work and the time of a run: what was simulated and where the time went. Every number
// is counted or measured around the stage it belongs to; nothing is estimated.

/** The stages a run spends its time in, after the compilation of the model. */
export type Stage = "load" | "simulation" | "analysis";

export interface Metrics {
  /** The replicates simulated, or read from the sample of another simulator. */
  replicates: number;
  /** The values of the replicates: one per replicate, time and variable. */
  values: number;
  /** The firings of reactions in the replicates, with the method of Gillespie. */
  firings: number | null;
  /** The workers which simulate, 0 for the sample of another simulator. */
  workers: number;
  /** The workers of the analysis. */
  analysisWorkers: number;
  seconds: {
    /** The compilation of the model when it was opened; `null` without a model. */
    compile: number | null;
    /** The start of the workers, their engines and the model in them. */
    load: number;
    /** The simulations of the replicates. */
    simulation: number;
    /** The tests of the sample, its report and its statistics. */
    analysis: number;
  };
}

/** The replicates simulated in a second; `null` before a simulation took time. */
export function replicatesPerSecond(metrics: Metrics): number | null {
  const { simulation } = metrics.seconds;
  return metrics.workers > 0 && simulation > 0 ? metrics.replicates / simulation : null;
}

/** The firings of reactions in a second, with the method of Gillespie. */
export function firingsPerSecond(metrics: Metrics): number | null {
  const { simulation } = metrics.seconds;
  return metrics.firings !== null && simulation > 0 ? metrics.firings / simulation : null;
}

/** The seconds of a run and of the compilation of its model. */
export function totalSeconds(metrics: Metrics): number {
  const { compile, load, simulation, analysis } = metrics.seconds;
  return (compile ?? 0) + load + simulation + analysis;
}

/** What a meter is told once: the shape of the run. */
export interface MeterSetup {
  /** The seconds of the compilation of the model, `null` without a model. */
  compile: number | null;
  workers: number;
  analysisWorkers: number;
  /** The values of a replicate: its times by its variables. */
  cells: number;
  /** Whether the replicates are stochastic simulations, which count their firings. */
  stochastic: boolean;
}

/**
 * Measures a run. The run enters its stages one after the other; the time between two
 * entries belongs to the stage entered first, so the stages add up to the run.
 */
export class Meter {
  private readonly seconds: Record<Stage, number> = { load: 0, simulation: 0, analysis: 0 };
  private stage: Stage | null = null;
  private since = 0;
  private replicates = 0;
  private firings = 0;

  constructor(
    private readonly setup: MeterSetup,
    private readonly now: () => number = () => performance.now(),
  ) {}

  /** The stage the run is in from now on. */
  enter(stage: Stage): void {
    this.stop();
    this.stage = stage;
    this.since = this.now();
  }

  /** The run is in no stage from now on. */
  stop(): void {
    if (this.stage !== null) {
      this.seconds[this.stage] += (this.now() - this.since) / 1000;
      this.stage = null;
    }
  }

  /** The replicates of the sample so far and the firings of their reactions. */
  count(replicates: number, firings: number | null = null): void {
    this.replicates = replicates;
    this.firings = firings ?? 0;
  }

  /** The metrics so far, with the time of the stage under way. */
  read(): Metrics {
    const seconds = { ...this.seconds };
    if (this.stage !== null) {
      seconds[this.stage] += (this.now() - this.since) / 1000;
    }
    return {
      replicates: this.replicates,
      values: this.replicates * this.setup.cells,
      firings: this.setup.stochastic ? this.firings : null,
      workers: this.setup.workers,
      analysisWorkers: this.setup.analysisWorkers,
      seconds: { compile: this.setup.compile, ...seconds },
    };
  }
}
