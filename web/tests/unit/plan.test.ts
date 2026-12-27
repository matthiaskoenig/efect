import { describe, expect, it } from "vitest";

import { chunkSize, chunks, isWorkersChoice, mostWorkers, workersOf } from "../../src/engine/plan";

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

describe("the workers of a run", () => {
  it("are every logical core at most", () => {
    expect(mostWorkers(8)).toBe(8);
    expect(mostWorkers(64)).toBe(64);
    expect(mostWorkers(2.5)).toBe(2);
  });

  it("are one for a browser which does not say", () => {
    expect(mostWorkers(undefined)).toBe(1);
    expect(mostWorkers(Number.NaN)).toBe(1);
    expect(mostWorkers(0)).toBe(1);
    expect(workersOf("max", undefined)).toBe(1);
  });

  it("are the choice: every core, or a number of them", () => {
    expect(workersOf("max", 8)).toBe(8);
    expect(workersOf(1, 8)).toBe(1);
    expect(workersOf(5, 8)).toBe(5);
    // the setting of a machine of more cores
    expect(workersOf(20, 8)).toBe(8);
  });

  it("are a choice only as the maximum or a whole number from 1 on", () => {
    expect(isWorkersChoice("max")).toBe(true);
    expect(isWorkersChoice(3)).toBe(true);
    for (const value of [0, -1, 1.5, "3", "all", null, undefined, Number.NaN]) {
      expect(isWorkersChoice(value)).toBe(false);
    }
  });
});
