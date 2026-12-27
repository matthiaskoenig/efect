// A sample in parts: the analysis runs in several workers, each with the same replicates and
// a contiguous part of the times. This is how the times are cut and how the answers of the
// parts become the answer of the whole sample.

import type { Summary } from "./efect";

/** The times of a part: the indices from `from` to before `to`. */
export interface TimeRange {
  from: number;
  to: number;
}

/**
 * Cuts `times` times into `parts` ranges at most, in order, whose lengths differ by one at
 * most. Every range has a time, so there are never more ranges than times.
 */
export function timeParts(times: number, parts: number): TimeRange[] {
  if (!Number.isSafeInteger(times) || times < 1) {
    throw new Error("a sample has a time at least");
  }
  const count = Math.max(1, Math.min(times, Math.floor(parts) || 1));
  const ranges: TimeRange[] = [];
  for (let part = 0; part < count; part++) {
    ranges.push({
      from: Math.floor((part * times) / count),
      to: Math.floor(((part + 1) * times) / count),
    });
  }
  return ranges;
}

/** The part which holds the time of an index, and the index of the time within it. */
export function partOfTime(ranges: TimeRange[], time: number): { part: number; time: number } {
  const part = ranges.findIndex((range) => time >= range.from && time < range.to);
  if (part < 0) {
    throw new Error(`the sample has no time ${time}`);
  }
  return { part, time: time - ranges[part]!.from };
}

/**
 * The evaluations of the EFECT error of a sample from the ones of its parts: the largest one
 * of every evaluation, because the error of a sample is the largest distance over its times.
 */
export function mergeErrors(parts: number[][]): Float64Array {
  const first = parts[0];
  if (first === undefined) {
    throw new Error("a sample has a part at least");
  }
  const merged = Float64Array.from(first);
  for (const errors of parts.slice(1)) {
    if (errors.length !== merged.length) {
      throw new Error("the parts of a sample differ in their evaluations");
    }
    for (let i = 0; i < merged.length; i++) {
      if (errors[i]! > merged[i]!) {
        merged[i] = errors[i]!;
      }
    }
  }
  return merged;
}

/**
 * The projections of a sample from the ones of its parts, of the test `joint`: their sums,
 * value by value. The projections are rounded so that the sums are exact, in any order.
 */
export function mergeProjections(parts: ArrayLike<number>[]): Float64Array {
  const total = Float64Array.from(parts[0] ?? []);
  for (const part of parts.slice(1)) {
    if (part.length !== total.length) {
      throw new Error("The projections of the parts are not of one size.");
    }
    for (let i = 0; i < total.length; i++) {
      total[i]! += part[i]!;
    }
  }
  return total;
}

/** The statistics of a sample from the ones of its parts, which are lists by time. */
export function mergeSummaries(parts: Summary[]): Summary {
  const first = parts[0];
  if (first === undefined) {
    throw new Error("a sample has a part at least");
  }
  return {
    size: first.size,
    variables: first.variables,
    times: parts.flatMap((part) => part.times),
    mean: parts.flatMap((part) => part.mean),
    stdev: parts.flatMap((part) => part.stdev),
    quantiles: first.quantiles.map((_, q) => parts.flatMap((part) => part.quantiles[q]!)),
  };
}

/**
 * Values by replicate, time and variable from the ones of the parts: the parts of a replicate
 * one after the other. `count` is the number of replicates.
 */
export function mergeReplicates(parts: ArrayLike<number>[], count: number): number[] {
  const merged: number[] = [];
  for (let replicate = 0; replicate < count; replicate++) {
    for (const values of parts) {
      const cells = values.length / count;
      for (let i = replicate * cells; i < (replicate + 1) * cells; i++) {
        merged.push(values[i]!);
      }
    }
  }
  return merged;
}

/**
 * The comma separated values of a sample from the ones of its parts: the rows of a replicate
 * of every part, one part after the other, below the header.
 */
export function mergeCsv(parts: string[], ranges: TimeRange[]): string {
  const rows = parts.map((text) => text.split("\n").filter((line) => line !== ""));
  const header = rows[0]?.[0];
  if (header === undefined) {
    return "";
  }
  const replicates = (rows[0]!.length - 1) / (ranges[0]!.to - ranges[0]!.from);
  const lines = [header];
  for (let replicate = 0; replicate < replicates; replicate++) {
    rows.forEach((part, index) => {
      const times = ranges[index]!.to - ranges[index]!.from;
      for (let row = 0; row < times; row++) {
        lines.push(part[1 + replicate * times + row]!);
      }
    });
  }
  return `${lines.join("\n")}\n`;
}

/**
 * Cuts comma separated values with the header `replicate,time,<variables>` into the parts of
 * the ranges: the rows of the times of every range, in their order, below the header.
 *
 * Gives `null` for values whose number of distinct times is not `times`: such a sample is
 * not cut, and the module says what is wrong with it.
 */
export function splitCsv(csv: string, times: number, ranges: TimeRange[]): string[] | null {
  const lines = csv.split(/\r?\n/u).filter((line) => line.trim() !== "");
  const header = lines[0];
  if (header === undefined) {
    return null;
  }
  const timeOf = (line: string): string => line.split(",", 2)[1]?.trim() ?? "";
  const distinct = [...new Set(lines.slice(1).map(timeOf))];
  if (distinct.length !== times || distinct.some((text) => !Number.isFinite(Number(text)))) {
    return null;
  }
  distinct.sort((a, b) => Number(a) - Number(b));
  const partOf = new Map<string, number>();
  ranges.forEach((range, part) => {
    for (let time = range.from; time < range.to; time++) {
      partOf.set(distinct[time]!, part);
    }
  });
  const parts = ranges.map(() => [header]);
  for (const line of lines.slice(1)) {
    parts[partOf.get(timeOf(line))!]!.push(line);
  }
  return parts.map((part) => `${part.join("\n")}\n`);
}
