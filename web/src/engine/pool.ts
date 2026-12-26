// The pool of the simulations: several workers, each with its own engine and the same
// prepared request, which simulate the pieces of a size.

import type { CompiledModel, SimAnswer } from "./messages";
import { type Chunk, chunkSize, chunks } from "./plan";
import { Rpc, type WorkerLike } from "./rpc";

export class SimPool {
  private readonly workers: Rpc<SimAnswer>[];
  /** The values of a replicate: its times by its variables. */
  private cells = 0;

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
  async load(model: CompiledModel, request: Record<string, unknown>): Promise<void> {
    const selections = request.selections as string[];
    const { times } = request.output as { times: number[] };
    this.cells = (selections.length - 1) * times.length;
    // The first worker alone, so a model which is refused is refused once and not once per
    // worker, and the others find the modules of the engine in the cache.
    const [first, ...rest] = this.workers;
    await first!.call({ kind: "load", model, request });
    await Promise.all(rest.map((worker) => worker.call({ kind: "load", model, request })));
  }

  /**
   * Simulates the replicates `first .. first + count`: their values by replicate, time and
   * variable. `progress` gets the number of replicates of this call which are done.
   */
  async simulate(
    first: number,
    count: number,
    progress: (done: number) => void = () => {},
  ): Promise<Float64Array> {
    const values = new Float64Array(count * this.cells);
    const pieces = chunks(first, count, chunkSize(this.cells));
    let next = 0;
    let done = 0;
    const work = async (worker: Rpc<SimAnswer>): Promise<void> => {
      for (;;) {
        const piece: Chunk | undefined = pieces[next++];
        if (piece === undefined) {
          return;
        }
        const answer = await worker.call<{ id: number; values: Float64Array }>({
          kind: "run",
          ...piece,
        });
        values.set(answer.values, (piece.first - first) * this.cells);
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
