// Requests and answers over a worker: every request has an id, which its answer repeats.

import type { Failure } from "./messages";

/** The part of a `Worker` the page uses, which a test replaces. */
export interface WorkerLike {
  postMessage(message: unknown, transfer?: Transferable[]): void;
  onmessage: ((event: MessageEvent) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
  terminate(): void;
}

/** A run was cancelled: its workers are gone. */
export class Cancelled extends Error {
  constructor() {
    super("The run was cancelled.");
    this.name = "Cancelled";
  }
}

/** The engine of a worker refused a request: the message is its reason. */
export class EngineFailure extends Error {
  constructor(message: string) {
    super(message);
    this.name = "EngineFailure";
  }
}

type Pending = { resolve: (answer: never) => void; reject: (error: Error) => void };

/** One worker and the requests it has not answered yet. */
export class Rpc<Answer extends { id: number }> {
  private next = 0;
  private readonly pending = new Map<number, Pending>();
  private dead = false;

  constructor(private readonly worker: WorkerLike) {
    worker.onmessage = (event: MessageEvent) => {
      const answer = event.data as Answer | Failure;
      const waiting = this.pending.get(answer.id);
      if (waiting === undefined) {
        return;
      }
      this.pending.delete(answer.id);
      if ("error" in answer) {
        waiting.reject(new EngineFailure(answer.error));
      } else {
        waiting.resolve(answer as never);
      }
    };
    worker.onerror = (event: ErrorEvent) => {
      // A worker which did not start, or threw outside a request: nothing it owes arrives.
      this.end(new EngineFailure(event.message || "A worker failed to start."));
    };
  }

  /** Sends a request, without its id, and gives its answer. */
  call<A extends Answer>(request: object, transfer: Transferable[] = []): Promise<A> {
    if (this.dead) {
      return Promise.reject(new Cancelled());
    }
    const id = this.next++;
    return new Promise<A>((resolve, reject) => {
      this.pending.set(id, { resolve: resolve as (answer: never) => void, reject });
      this.worker.postMessage({ ...request, id }, transfer);
    });
  }

  /** Stops the worker. Every request it has not answered fails as cancelled. */
  terminate(): void {
    this.end(new Cancelled());
  }

  private end(error: Error): void {
    if (this.dead) {
      return;
    }
    this.dead = true;
    this.worker.terminate();
    for (const waiting of this.pending.values()) {
      waiting.reject(error);
    }
    this.pending.clear();
  }
}
