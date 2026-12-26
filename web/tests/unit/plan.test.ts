import { describe, expect, it } from "vitest";

import { chunkSize, chunks, workerCount } from "../../src/engine/plan";

describe("chunks", () => {
  it("cuts the replicates into pieces in order", () => {
    expect(chunks(100, 250, 100)).toEqual([
      { first: 100, count: 100 },
      { first: 200, count: 100 },
      { first: 300, count: 50 },
    ]);
  });

  it("covers every replicate exactly once", () => {
    const pieces = chunks(7, 1001, 64);
    expect(pieces.reduce((sum, piece) => sum + piece.count, 0)).toBe(1001);
    pieces.forEach((piece, index) => {
      expect(piece.first).toBe(index === 0 ? 7 : pieces[index - 1]!.first + 64);
    });
  });

  it("gives no piece for no replicate", () => {
    expect(chunks(5, 0, 10)).toEqual([]);
  });

  it("refuses what is no whole number", () => {
    expect(() => chunks(0, 1.5, 10)).toThrow();
    expect(() => chunks(-1, 10, 10)).toThrow();
    expect(() => chunks(0, 10, 0)).toThrow();
  });
});

describe("chunkSize", () => {
  it("depends on the shape of the sample only", () => {
    expect(chunkSize(51)).toBe(256);
    expect(chunkSize(5 * 51)).toBe(64);
    expect(chunkSize(1e9)).toBe(1);
    expect(chunkSize(0)).toBe(256);
  });
});

describe("workerCount", () => {
  it("leaves a core to the page", () => {
    expect(workerCount(8)).toBe(7);
    expect(workerCount(1)).toBe(1);
    expect(workerCount(64)).toBe(32);
  });

  it("is one for a browser which does not say", () => {
    expect(workerCount(undefined)).toBe(1);
    expect(workerCount(Number.NaN)).toBe(1);
  });
});
