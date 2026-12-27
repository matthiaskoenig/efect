import { describe, expect, it } from "vitest";

import {
  mergeCsv,
  mergeErrors,
  mergeProjections,
  mergeReplicates,
  mergeSummaries,
  partOfTime,
  splitCsv,
  timeParts,
} from "../../src/engine/parts";
import { analysisCount } from "../../src/engine/plan";

describe("timeParts", () => {
  it("cuts the times into contiguous ranges of nearly equal lengths", () => {
    expect(timeParts(51, 4)).toEqual([
      { from: 0, to: 12 },
      { from: 12, to: 25 },
      { from: 25, to: 38 },
      { from: 38, to: 51 },
    ]);
  });

  it("covers every time once, whatever the number of parts", () => {
    for (const parts of [1, 2, 3, 7, 20, 51, 64]) {
      const ranges = timeParts(51, parts);
      expect(ranges).toHaveLength(Math.min(51, parts));
      expect(ranges[0]!.from).toBe(0);
      expect(ranges.at(-1)!.to).toBe(51);
      ranges.forEach((range, index) => {
        expect(range.to).toBeGreaterThan(range.from);
        expect(range.from).toBe(index === 0 ? 0 : ranges[index - 1]!.to);
      });
    }
  });

  it("has never more parts than times, and one at least", () => {
    expect(timeParts(2, 16)).toEqual([
      { from: 0, to: 1 },
      { from: 1, to: 2 },
    ]);
    expect(timeParts(5, 0)).toEqual([{ from: 0, to: 5 }]);
    expect(() => timeParts(0, 4)).toThrow();
  });

  it("finds the part of a time", () => {
    const ranges = timeParts(10, 3);
    expect(partOfTime(ranges, 0)).toEqual({ part: 0, time: 0 });
    expect(partOfTime(ranges, 3)).toEqual({ part: 1, time: 0 });
    expect(partOfTime(ranges, 9)).toEqual({ part: 2, time: 3 });
    expect(() => partOfTime(ranges, 10)).toThrow(/no time/);
  });
});

describe("the answers of the parts", () => {
  it("give the largest error of every evaluation", () => {
    const merged = mergeErrors([
      [0.1, 0.5, 0.2],
      [0.3, 0.1, 0.2],
      [0.2, 0.4, 0.9],
    ]);
    expect(Array.from(merged)).toEqual([0.3, 0.5, 0.9]);
    expect(Array.from(mergeErrors([[0.1, 0.2]]))).toEqual([0.1, 0.2]);
    expect(() => mergeErrors([])).toThrow();
    expect(() => mergeErrors([[1], [1, 2]])).toThrow(/differ/);
  });

  it("give the statistics by time", () => {
    const part = (times: number[], mean: number[]) => ({
      size: 4,
      variables: ["x"],
      times,
      mean,
      stdev: mean.map((x) => x / 10),
      quantiles: [mean.map((x) => x - 1), mean.map((x) => x + 1)],
    });
    expect(mergeSummaries([part([0, 1], [5, 6]), part([2], [7])])).toEqual(
      part([0, 1, 2], [5, 6, 7]),
    );
  });

  it("give the values of a replicate one part after the other", () => {
    // two replicates of two variables: the first part has two times, the second one
    const first = [1, 2, 3, 4, 11, 12, 13, 14];
    const second = [5, 6, 15, 16];
    expect(mergeReplicates([first, second], 2)).toEqual([1, 2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16]);
    expect(mergeReplicates([[], []], 0)).toEqual([]);
  });
});

describe("comma separated values", () => {
  const csv = "replicate,time,x,y\n0,0,1,2\n0,0.5,3,4\n0,1,5,6\n1,0,7,8\n1,0.5,9,10\n1,1,11,12\n";
  const ranges = timeParts(3, 2);

  it("are cut by the times and merge back", () => {
    const parts = splitCsv(csv, 3, ranges);
    expect(parts).toEqual([
      "replicate,time,x,y\n0,0,1,2\n1,0,7,8\n",
      "replicate,time,x,y\n0,0.5,3,4\n0,1,5,6\n1,0.5,9,10\n1,1,11,12\n",
    ]);
    expect(mergeCsv(parts!, ranges)).toBe(csv);
  });

  it("are cut whatever the ends of the lines and the order of the rows of a replicate", () => {
    const windows = "replicate,time,x\r\n0,1,5\r\n0,0,1\r\n";
    expect(splitCsv(windows, 2, timeParts(2, 2))).toEqual([
      "replicate,time,x\n0,0,1\n",
      "replicate,time,x\n0,1,5\n",
    ]);
  });

  it("are not cut when their times are not the ones expected", () => {
    expect(splitCsv(csv, 4, timeParts(4, 2))).toBeNull();
    expect(splitCsv("replicate,time,x\n0,soon,1\n", 1, timeParts(1, 1))).toBeNull();
    expect(splitCsv("", 1, timeParts(1, 1))).toBeNull();
  });
});

describe("analysisCount", () => {
  it("is every core", () => {
    expect(analysisCount(8)).toBe(8);
    expect(analysisCount(undefined)).toBe(1);
  });
});

describe("mergeProjections", () => {
  it("adds the projections of the parts, value by value", () => {
    expect([...mergeProjections([[1, 2, 3]])]).toEqual([1, 2, 3]);
    expect([
      ...mergeProjections([
        [0.25, -1, 2],
        [0.5, 1, 0],
        [0, 0.125, -2],
      ]),
    ]).toEqual([0.75, 0.125, 0]);
    expect(mergeProjections([])).toHaveLength(0);
  });

  it("refuses parts which are not of one size", () => {
    expect(() => mergeProjections([[1, 2], [1]])).toThrow("not of one size");
  });
});
