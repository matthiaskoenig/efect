import { describe, expect, it } from "vitest";

import { edfAt, edfPoints, edfSize } from "../../src/components/charts/edf";

const EXACT = { values: [1, 2, 4], counts: [1, 2, 1], exact: true };
// the smallest value and the quartiles of 8 values
const COMPRESSED = { values: [0, 1, 2, 3, 5], counts: [1, 1, 2, 2, 2], exact: false };

describe("an empirical distribution function", () => {
  it("has the size of its sample", () => {
    expect(edfSize(EXACT)).toBe(4);
    expect(edfSize(COMPRESSED)).toBe(8);
  });

  it("is the share of the sample up to a value", () => {
    expect(edfAt(EXACT, 0.5)).toBe(0);
    expect(edfAt(EXACT, 1)).toBe(0.25);
    expect(edfAt(EXACT, 3.9)).toBe(0.75);
    expect(edfAt(EXACT, 4)).toBe(1);
    expect(edfAt(COMPRESSED, 2.5)).toBe(0.5);
  });

  it("is drawn as its steps when it is exact", () => {
    const { xs, ys } = edfPoints(EXACT);
    expect(xs.slice(1, -1)).toEqual([1, 1, 2, 2, 4, 4]);
    expect(ys.slice(1, -1)).toEqual([0, 0.25, 0.25, 0.75, 0.75, 1]);
    // flat from the edge of the plot and to it
    expect([xs[0]! < 1, ys[0], xs.at(-1)! > 4, ys.at(-1)]).toEqual([true, 0, true, 1]);
  });

  it("is drawn as the line through its knots when it is compressed", () => {
    const { xs, ys } = edfPoints(COMPRESSED);
    expect(xs.slice(1, -1)).toEqual([0, 0, 1, 2, 3, 5]);
    expect(ys.slice(1, -1)).toEqual([0, 0.125, 0.25, 0.5, 0.75, 1]);
  });

  it("of one value is a step", () => {
    const { xs, ys } = edfPoints({ values: [0], counts: [5], exact: true });
    expect(xs.slice(1, -1)).toEqual([0, 0]);
    expect(ys).toEqual([0, 0, 1, 1]);
    expect(xs[0]! < 0 && xs.at(-1)! > 0).toBe(true);
  });
});
