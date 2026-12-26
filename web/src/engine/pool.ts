// The pool of the simulations: several workers, each with its own engine and the same
// prepared request, which simulate the pieces of a size.

import type { CompiledModel, SimAnswer } from "./messages";
import type { TimeRange } from "./parts";
import { type Chunk, chunkSize, chunks } from "./plan";
import { isStochastic } from "./request";
import { Rpc, type WorkerLike } from "./rpc";

export class SimPool {
  private readonly workers: Rpc<SimAnswer>[];
  /** The values of a replicate: its times by its variables. */
  private cells = 0;
  private variables = 0;
  private parts: TimeRange[] = [];
  /**
   * The firings of reactions in the replicates simulated so far, as the engines counted
   * them; `null` for a request which is no stochastic simulation.
   */
  firings: number | null = null;

  constructor(create: () => WorkerLike, size: number) {
    this.workers = Array.from({ length: Math.max(1, size) }, () => new Rpc<SimAnswer>(create()));
  }

  get size(): number {
    return this.workers.length;
  }

  /**
   * Loads the model into every worker and prepares the request. A model the engine refuses
   * (events under Gillespie, for one) fails here with the reason of the engine.
   */
  async load(
    model: CompiledModel,
    request: Record<string, unknown>,
    parts?: TimeRange[],
  ): Promise<void> {
    const selections = request.selections as string[];
    const { times } = request.output as { times: number[] };
    this.variables = selections.length - 1;
    this.cells = this.variables * times.length;
    this.parts = parts ?? [{ from: 0, to: times.length }];
    this.firings = isStochastic(request) ? 0 : null;
    const message = { kind: "load", model, request, parts: this.parts };
    // The first worker alone, so a model which is refused is refused once and not once per
    // worker, and the others find the modules of the engine in the cache.
    const [first, ...rest] = this.workers;
    await first!.call(message);
    await Promise.all(rest.map((worker) => worker.call(message)));
  }

  /**
   * Simulates the replicates `first .. first + count`: for every part of the times their
   * values by replicate, time and variable. `progress` gets the number of replicates of this
   * call which are done.
   */
  async simulate(
    first: number,
    count: number,
    progress: (done: number) => void = () => {},
  ): Promise<Float64Array[]> {
    const widths = this.parts.map((part) => (part.to - part.from) * this.variables);
    const values = widths.map((width) => new Float64Array(count * width));
    const pieces = chunks(first, count, chunkSize(this.cells));
    let next = 0;
    let done = 0;
    const work = async (worker: Rpc<SimAnswer>): Promise<void> => {
      for (;;) {
        const piece: Chunk | undefined = pieces[next++];
        if (piece === undefined) {
          return;
        }
        const answer = await worker.call<{ id: number; values: Float64Array[]; firings?: number }>({
          kind: "run",
          ...piece,
        });
        answer.values.forEach((part, index) => {
          values[index]!.set(part, (piece.first - first) * widths[index]!);
        });
        if (this.firings !== null) {
          this.firings += answer.firings ?? 0;
        }
        done += piece.count;
        progress(done);
      }
    };
    await Promise.all(this.workers.map(work));
    return values;
  }

  /** Stops every worker: what they simulate fails as cancelled. */
  terminate(): void {
    for (const worker of this.workers) {
      worker.terminate();
    }
  }
}
