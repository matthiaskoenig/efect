import { describe, expect, it } from "vitest";

import { count, pValue, seconds, significant } from "../../src/model/format";
import { defaultMethod, defaultVariables, describeModel } from "../../src/model/model";
import { overTime, replicatesOverTime } from "../../src/model/sample";

const description = (extra: object = {}) =>
  JSON.stringify({
    id: "m",
    states: [
      { id: "X", kind: { species: { compartment: "c" } } },
      { id: "k", kind: "parameter" },
    ],
    time_unit: "second",
    stochastic: { reactions: [{ id: "r" }] },
    ...extra,
  });

describe("describeModel", () => {
  it("reads the states and whether Gillespie simulates the model", () => {
    const info = describeModel(description());
    expect(info.id).toBe("m");
    expect(info.variables).toEqual([
      { id: "X", species: true },
      { id: "k", species: false },
    ]);
    expect(info.reactions).toBe(true);
    expect(info.timeUnit).toBe("second");
    expect(defaultMethod(info)).toBe("gillespie");
    expect(defaultVariables(info)).toEqual(["X"]);
  });

  it("chooses the deterministic method for a model Gillespie refuses", () => {
    const info = describeModel(
      description({ stochastic: { reactions: [{}], refused: ["a rate rule"] } }),
    );
    expect(info.refused).toEqual(["a rate rule"]);
    expect(defaultMethod(info)).toBe("deterministic");
  });

  it("chooses the states of a model without species, and few of many", () => {
    const states = Array.from({ length: 20 }, (_, i) => ({ id: `p${i}`, kind: "parameter" }));
    const info = describeModel(description({ states, stochastic: undefined }));
    expect(defaultMethod(info)).toBe("deterministic");
    expect(defaultVariables(info)).toEqual(["p0", "p1", "p2", "p3", "p4", "p5"]);
  });
});

describe("the values of a variable", () => {
  // two variables at three times
  const cells = [1, 10, 2, 20, 3, 30];

  it("are every n-th cell", () => {
    expect(overTime(cells, 2, 0)).toEqual([1, 2, 3]);
    expect(overTime(cells, 2, 1)).toEqual([10, 20, 30]);
  });

  it("are split by replicate", () => {
    const two = [...cells, ...cells.map((x) => -x)];
    expect(replicatesOverTime(two, 2, 2, 1)).toEqual([
      [10, 20, 30],
      [-10, -20, -30],
    ]);
    expect(replicatesOverTime([], 0, 2, 0)).toEqual([]);
  });
});

describe("the text of a number", () => {
  it("has significant figures", () => {
    expect(significant(0.05567)).toBe("0.0557");
    expect(significant(0.07)).toBe("0.07");
    expect(significant(0)).toBe("0");
    expect(significant(1234567)).toBe("1.23e6");
    expect(significant(0.000012345)).toBe("1.23e-5");
    expect(significant(1e-5)).toBe("1e-5");
  });

  it("separates the thousands of a count", () => {
    expect(count(10982)).toBe("10\u202f982");
    expect(count(100)).toBe("100");
    expect(count(1234567)).toBe("1\u202f234\u202f567");
  });

  it("bounds a small p-value", () => {
    expect(pValue(0.00001)).toBe("< 0.001");
    expect(pValue(0.4321)).toBe("0.432");
  });

  it("writes seconds", () => {
    expect(seconds(2.34)).toBe("2.3 s");
    expect(seconds(41.7)).toBe("42 s");
  });
});
