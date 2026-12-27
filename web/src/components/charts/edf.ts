// An empirical distribution function as a chart draws it.

import type { Edf } from "../../engine/efect";

/** The number of values of the sample of a function. */
export function edfSize(edf: Edf): number {
  return edf.counts.reduce((sum, count) => sum + count, 0);
}

/**
 * The share of the sample up to `x`. Between the knots of a compressed function it is the
 * share at the knot below, a lower bound.
 */
export function edfAt(edf: Edf, x: number): number {
  let below = 0;
  for (let i = 0; i < edf.values.length && edf.values[i]! <= x; i++) {
    below += edf.counts[i]!;
  }
  return below / edfSize(edf);
}

/**
 * The points of the line of a function: the corners of its steps for an exact function,
 * its knots for a compressed one. An exact function runs flat from the edge of the plot
 * and to it, which the infinite ends say: a chart clips them.
 */
export function edfPoints(edf: Edf): { xs: number[]; ys: number[] } {
  const size = edfSize(edf);
  const xs: number[] = [];
  const ys: number[] = [];
  let below = 0;
  for (let i = 0; i < edf.values.length; i++) {
    const value = edf.values[i]!;
    if (edf.exact || i === 0) {
      xs.push(value);
      ys.push(below / size);
    }
    below += edf.counts[i]!;
    xs.push(value);
    ys.push(below / size);
  }
  const span = Math.max(1, Math.abs(xs.at(-1)! - xs[0]!), Math.abs(xs[0]!));
  return {
    xs: [xs[0]! - span, ...xs, xs.at(-1)! + span],
    ys: [0, ...ys, 1],
  };
}
