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

/** More than this and workers compete for cores rather than adding anything. */
export const MOST_WORKERS = 32;

/**
 * How many workers simulate: one below the number of logical cores, so the page and the
 * worker of the test keep a core.
 */
export function workerCount(cores: unknown): number {
  if (typeof cores !== "number" || !Number.isFinite(cores)) {
    return 1;
  }
  return Math.min(MOST_WORKERS, Math.max(1, Math.floor(cores) - 1));
}

/**
 * How many workers analyse at most: every logical core. The simulations and the tests of a
 * run take turns, so the two kinds of worker do not compete.
 */
export function analysisCount(cores: unknown): number {
  if (typeof cores !== "number" || !Number.isFinite(cores)) {
    return 1;
  }
  return Math.min(MOST_WORKERS, Math.max(1, Math.floor(cores)));
}
