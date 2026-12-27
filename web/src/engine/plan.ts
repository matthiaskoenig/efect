// How the replicates of a size are cut into pieces for the workers.

/** A piece: `count` replicates from the replicate `first` on. */
export interface Chunk {
  first: number;
  count: number;
}

/** The doubles a piece carries at most, so a message stays small and progress stays even. */
const CHUNK_VALUES = 16384;

/** The replicates of a piece at most. */
const MOST = 256;

/**
 * The replicates of a piece of a sample with `cells` values per replicate.
 *
 * It depends on the shape of the sample only, never on the number of workers. The values do
 * not depend on it either: the replicate `i` is the point `i` of the request wherever it is
 * simulated.
 */
export function chunkSize(cells: number): number {
  return Math.max(1, Math.min(MOST, Math.floor(CHUNK_VALUES / Math.max(1, cells))));
}

/** The pieces of the replicates `first .. first + count`, in order. */
export function chunks(first: number, count: number, size: number): Chunk[] {
  if (![first, count, size].every(Number.isSafeInteger) || first < 0 || count < 0 || size < 1) {
    throw new Error("the replicates of a plan are whole numbers");
  }
  const pieces: Chunk[] = [];
  for (let done = 0; done < count; done += size) {
    pieces.push({ first: first + done, count: Math.min(size, count - done) });
  }
  return pieces;
}

/** The workers of a run: every logical core of the machine, or a number of them. */
export type WorkersChoice = "max" | number;

/**
 * The most workers a run takes: the logical cores the browser names
 * (`navigator.hardwareConcurrency`), and one where it names none.
 */
export function mostWorkers(cores: unknown): number {
  if (typeof cores !== "number" || !Number.isFinite(cores)) {
    return 1;
  }
  return Math.max(1, Math.floor(cores));
}

/** Whether a value is a choice of the workers, as a setting stores it. */
export function isWorkersChoice(value: unknown): value is WorkersChoice {
  return (
    value === "max" || (typeof value === "number" && Number.isSafeInteger(value) && value >= 1)
  );
}

/**
 * The workers of a choice on a machine of `cores` logical cores: a number above the cores,
 * as a setting of another machine may be, is the cores.
 *
 * The same number simulates and analyses. The simulations and the tests of a run take turns,
 * so the two kinds of worker do not compete, and the thread of the page only passes
 * messages on: it needs no core of its own.
 */
export function workersOf(choice: WorkersChoice, cores: unknown): number {
  const most = mostWorkers(cores);
  return choice === "max" ? most : Math.min(most, Math.max(1, Math.floor(choice)));
}
