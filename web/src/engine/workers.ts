// The workers of the page. Each is a module worker which Vite builds as a chunk of its own.

import type { WorkerLike } from "./rpc";

/** What makes the workers; a test gives its own. */
export interface Workers {
  compile(): WorkerLike;
  sim(): WorkerLike;
  efect(): WorkerLike;
  /** The number of workers which simulate. */
  cores: number;
  /** The number of workers of the analysis at most. */
  analysisCores: number;
}

export function browserWorkers(cores: number, analysisCores: number): Workers {
  return {
    compile: () =>
      new Worker(new URL("./compile.worker.ts", import.meta.url), {
        type: "module",
        name: "efect-compile",
      }),
    sim: () =>
      new Worker(new URL("./sim.worker.ts", import.meta.url), {
        type: "module",
        name: "efect-simulate",
      }),
    efect: () =>
      new Worker(new URL("./efect.worker.ts", import.meta.url), {
        type: "module",
        name: "efect-analysis",
      }),
    cores,
    analysisCores,
  };
}
