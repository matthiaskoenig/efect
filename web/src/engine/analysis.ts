// The analysis of a sample in several workers. Every worker has its own efect module and a
// part of the sample: the same replicates with a contiguous part of the times. A test fans
// out to the parts and the answers are merged (`parts.ts`); the sampling and the workflow of
// a modeler, which are small, live in the module of the first worker.

import {
  type Comparison,
  type Distance,
  type Ecf,
  EfectClient,
  type EfectReport,
  type ModelerOptions,
  type ModelerState,
  type SampleHandle,
  type Sampling,
  type SizeTest,
  type Summary,
} from "./efect";
import {
  type TimeRange,
  mergeCsv,
  mergeErrors,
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

  /**
   * The test of a curator: whether the sample reproduces the report. The parts of the report
   * go to the workers of their times. Afterwards the sample is the one the test took: the
   * variables and the times of the report, in its order.
   */
  async compare(report: EfectReport, progress: (evaluations: number) => void): Promise<Comparison> {
    const sampling = await this.lead.curatorSampling(report);
    const whole = this.ranges.length === 1;
    const prepared = await this.each(async (client, sample, part) => {
      const { from, to } = this.ranges[part]!;
      const piece = whole ? report : await client.reportPart(report, from, to);
      const own = await client.curatorPrepare(piece, sample);
      await client.dropSample(sample);
      return { own, distance: await client.curatorDistance(piece, own) };
    });
    this.samples = prepared.map(({ own }) => own);
    this.size = this.samples[0]!.size;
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
