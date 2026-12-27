// The analysis of a sample in several workers. Every worker has its own efect module and a
// part of the sample: the same replicates with a contiguous part of the times. A test fans
// out to the parts and the answers are merged (`parts.ts`); the sampling and the workflow of
// a modeler, which are small, live in the module of the first worker.

import {
  type AnyComparison,
  type AnyReport,
  type Comparison,
  type Distance,
  type DistributionOptions,
  type Ecf,
  type Edf,
  EfectClient,
  type EfectReport,
  type JointComparison,
  type JointReport,
  type KsComparison,
  type KsReport,
  type ModelerOptions,
  type ModelerState,
  type ProjectorPlan,
  type SampleHandle,
  type Sampling,
  type SizeTest,
  type Summary,
  reportTest,
} from "./efect";
import {
  type TimeRange,
  mergeCsv,
  mergeErrors,
  mergeProjections,
  mergeReplicates,
  mergeSummaries,
  partOfTime,
  timeParts,
} from "./parts";
import type { WorkerLike } from "./rpc";

export class Analysis {
  /** The times of every part. */
  readonly ranges: TimeRange[];
  private readonly clients: EfectClient[];
  /** The sample of every part, in the module of its worker. */
  private samples: SampleHandle[] = [];
  /** The calibration replicates of the test `joint`, once they are set aside. */
  private calibration: SampleHandle[] = [];
  /** The number of replicates. */
  size = 0;

  /** Starts a worker for every part of `times` times, `most` at most. */
  constructor(create: () => WorkerLike, times: number, most: number) {
    this.ranges = timeParts(times, most);
    this.clients = this.ranges.map(() => new EfectClient(create()));
  }

  /** The module of the sampling and of the workflow. */
  private get lead(): EfectClient {
    return this.clients[0]!;
  }

  private each<T>(call: (client: EfectClient, sample: SampleHandle, part: number) => Promise<T>) {
    return Promise.all(this.clients.map((client, part) => call(client, this.samples[part]!, part)));
  }

  /** An empty sample of the variables and the times, a part in every worker. */
  async create(variables: string[], times: number[]): Promise<void> {
    this.samples = await Promise.all(
      this.clients.map((client, part) => {
        const { from, to } = this.ranges[part]!;
        return client.createSample(variables, times.slice(from, to));
      }),
    );
    this.size = 0;
  }

  /** A sample of comma separated values, cut into the parts of the times. */
  async fromCsv(parts: string[]): Promise<void> {
    this.samples = await Promise.all(
      this.clients.map((client, part) => client.sampleFromCsv(parts[part]!)),
    );
    this.size = this.samples[0]!.size;
  }

  /** Appends replicates: for every part their values, whose buffers move to the workers. */
  async push(values: Float64Array[], sigFigs?: number): Promise<void> {
    const sizes = await this.each((client, sample, part) =>
      client.push(sample, values[part]!, sigFigs),
    );
    this.size = sizes[0]!;
  }

  /**
   * The sampling of the test for reproducibility of the samples given, one of every part:
   * every increment is evaluated by all workers at once and the largest evaluations are
   * taken. Gives the sampler, which a workflow or a curator takes.
   */
  private async sample(
    samples: SampleHandle[],
    sampling: Sampling,
    progress: (evaluations: number) => void,
  ): Promise<number> {
    const created = await this.lead.createSampler(samples[0]!.size, sampling);
    let next = created.next;
    while (next !== null) {
      const increment = next;
      const errors = await Promise.all(
        this.clients.map((client, part) =>
          client.testIncrement(samples[part]!, sampling, increment),
        ),
      );
      const state = await this.lead.pushSampler(created.sampler, mergeErrors(errors));
      progress(state.evaluations);
      next = state.next;
    }
    return created.sampler;
  }

  createModeler(options: ModelerOptions): Promise<ModelerState & { modeler: number }> {
    return this.lead.createModeler(options);
  }

  /** The test of the next size of a workflow, of the sample as it is. */
  async test(
    modeler: number,
    sampling: Sampling,
    progress: (evaluations: number) => void,
  ): Promise<ModelerState & { test: SizeTest }> {
    const sampler = await this.sample(this.samples, sampling, progress);
    return this.lead.modelerRecord(modeler, sampler);
  }

  /** The EFECT report of the sample, which the test given accepted. */
  async report(
    test: SizeTest,
    options: { ecf?: { count?: number; periods?: number }; sigFigs: number },
  ): Promise<EfectReport> {
    const parts = await this.each((client, sample) => client.reportOfSample(sample, test, options));
    return this.lead.mergeReports(parts);
  }

  /** The sample size at which `hypotheses` distribution functions stay within the tolerance. */
  sampleSize(hypotheses: number, options: DistributionOptions): Promise<number> {
    return this.lead.sampleSize(hypotheses, options);
  }

  /** The report of the test `ks` of the sample: the distribution function of every cell. */
  async ksReport(options: DistributionOptions): Promise<KsReport> {
    const cells = await this.each((client, sample) => client.ksCells(sample, options.knots));
    const { variables } = this.samples[0]!;
    const times = this.samples.flatMap((sample) => sample.times);
    return this.lead.ksReport({ variables, times, size: this.size }, cells.flat(), options);
  }

  /**
   * Takes the sample as the calibration replicates of the test `joint`: their means and
   * standard deviations are the constants of the projection. The sample is empty
   * afterwards, for the replicates of the report.
   */
  async calibrate(options: DistributionOptions): Promise<ProjectorPlan> {
    const constants = await this.each((client, sample) => client.calibrate(sample));
    const { variables } = this.samples[0]!;
    const plan = await this.lead.jointProjector(
      variables.length,
      {
        means: constants.flatMap((part) => part.means),
        stdevs: constants.flatMap((part) => part.stdevs),
      },
      options,
    );
    this.calibration = this.samples;
    this.samples = await this.each((client, sample) =>
      client.createSample(sample.variables, sample.times),
    );
    this.size = 0;
    return plan;
  }

  /**
   * The report of the test `joint` of the sample, with the projection of the calibration
   * replicates, and the projections of the replicates, by direction. The projections of
   * the parts of the times add up exactly, so the report is the one of the whole sample.
   */
  async jointReport(
    plan: ProjectorPlan,
    options: DistributionOptions,
  ): Promise<{ report: JointReport; projections: Float64Array }> {
    const pieces = await this.each(async (client, sample, part) => {
      const { from } = this.ranges[part]!;
      const [projections, cells] = await Promise.all([
        client.project(sample, plan.projector, from),
        client.constantCells(sample, plan.projector, from, options.knots),
      ]);
      return { projections, cells };
    });
    const projections = mergeProjections(pieces.map((piece) => piece.projections));
    const { variables } = this.samples[0]!;
    const report = await this.lead.jointReport(
      {
        variables,
        times: this.samples.flatMap((sample) => sample.times),
        calibration_size: this.calibration[0]?.size ?? 0,
      },
      plan.projector,
      // the module takes a copy: the buffer of this one stays here for the plots
      projections.slice(),
      pieces.flatMap((piece) => piece.cells),
      options,
    );
    return { report, projections };
  }

  /** The distribution function of values, from the module of the first worker. */
  edfOf(values: Float64Array, knots: number): Promise<Edf> {
    return this.lead.edf(values, knots);
  }

  /**
   * The distribution function of the cell of a time and a variable, of the replicates of a
   * range, from the worker which holds the time.
   */
  edf(
    time: number,
    variable: number,
    options: { knots: number; from?: number; to?: number },
  ): Promise<Edf> {
    const at = partOfTime(this.ranges, time);
    return this.clients[at.part]!.sampleEdf(this.samples[at.part]!, at.time, variable, options);
  }

  /**
   * The test of a curator: whether the sample reproduces the report, by the test of the
   * report. Afterwards the sample is the one the test took: the variables and the times of
   * the report, in its order.
   */
  compare(report: AnyReport, progress: (evaluations: number) => void): Promise<AnyComparison> {
    const test = reportTest(report);
    if (test === "ks") {
      return this.compareKs(report as KsReport);
    }
    if (test === "joint") {
      return this.compareJoint(report as JointReport);
    }
    return this.compareEfect(report as EfectReport, progress);
  }

  /** Takes the prepared samples of a curator as the sample. */
  private adopt(prepared: SampleHandle[]): void {
    this.samples = prepared;
    this.size = prepared[0]!.size;
  }

  /** The parts of the report go to the workers of their times, which give their statistics. */
  private async compareKs(report: KsReport): Promise<KsComparison> {
    const whole = this.ranges.length === 1;
    const prepared = await this.each(async (client, sample, part) => {
      const { from, to } = this.ranges[part]!;
      const piece = whole ? report : await client.reportPart(report, from, to);
      const own = await client.curatorPrepare(piece, sample);
      await client.dropSample(sample);
      return { own, statistics: await client.ksDistances(piece, own) };
    });
    this.adopt(prepared.map(({ own }) => own));
    return this.lead.ksDecide(
      report,
      prepared.flatMap(({ statistics }) => statistics),
    );
  }

  /** Every worker projects its times; the projections add up to the ones of the sample. */
  private async compareJoint(report: JointReport): Promise<JointComparison> {
    const prepared = await this.each(async (client, sample, part) => {
      const range = this.ranges[part]!;
      const own = await client.curatorPrepare(report, sample, range);
      await client.dropSample(sample);
      return { own, ...(await client.jointDistances(report, own, range.from)) };
    });
    this.adopt(prepared.map(({ own }) => own));
    return this.lead.jointDecide(
      report,
      mergeProjections(prepared.map(({ projections }) => projections)),
      prepared.flatMap(({ statistics }) => statistics),
    );
  }

  /** The parts of the report go to the workers of their times. */
  private async compareEfect(
    report: EfectReport,
    progress: (evaluations: number) => void,
  ): Promise<Comparison> {
    const sampling = await this.lead.curatorSampling(report);
    const whole = this.ranges.length === 1;
    const prepared = await this.each(async (client, sample, part) => {
      const { from, to } = this.ranges[part]!;
      const piece = whole ? report : await client.reportPart(report, from, to);
      const own = await client.curatorPrepare(piece, sample);
      await client.dropSample(sample);
      return { own, distance: await client.curatorDistance(piece, own) };
    });
    this.adopt(prepared.map(({ own }) => own));
    const sampler = await this.sample(
      prepared.map(({ own }) => own),
      sampling,
      progress,
    );
    const distances: Distance[] = prepared.map(({ distance }) => distance);
    return this.lead.curatorDecide(distances, sampler);
  }

  async summary(quantiles: number[]): Promise<Summary> {
    return mergeSummaries(await this.each((client, sample) => client.summary(sample, quantiles)));
  }

  /** The values of the first replicates, by replicate, time and variable. */
  async trajectories(count: number): Promise<{ count: number; values: number[] }> {
    const parts = await this.each((client, sample) => client.trajectories(sample, count));
    const found = parts[0]!.count;
    return {
      count: found,
      values: mergeReplicates(
        parts.map((part) => part.values),
        found,
      ),
    };
  }

  /** The ECF of the cell of a time and a variable, from the worker which holds the time. */
  ecf(
    time: number,
    variable: number,
    options: { count?: number; periods?: number; finalValue?: number; size?: number },
  ): Promise<Ecf> {
    const at = partOfTime(this.ranges, time);
    return this.clients[at.part]!.ecf(this.samples[at.part]!, at.time, variable, options);
  }

  /** The sample as comma separated values. */
  async csv(): Promise<string> {
    return mergeCsv(await this.each((client, sample) => client.csv(sample)), this.ranges);
  }

  /** Stops the workers: what they evaluate fails as cancelled. */
  terminate(): void {
    for (const client of this.clients) {
      client.terminate();
    }
  }
}
