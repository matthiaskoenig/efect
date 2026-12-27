import { describe, expect, it } from "vitest";

import {
  bandPath,
  linePath,
  linearScale,
  linearTicks,
  logScale,
  logTicks,
  nearest,
  signalFraction,
  padded,
  tickText,
} from "../../src/components/charts/scale";

describe("ticks", () => {
  it("are round numbers of a linear axis", () => {
    expect(linearTicks(0, 50, 5)).toEqual([0, 10, 20, 30, 40, 50]);
    expect(linearTicks(-1.05, 1.05, 5)).toEqual([-1, -0.5, 0, 0.5, 1]);
    expect(linearTicks(0, 0.3, 3)).toEqual([0, 0.1, 0.2, 0.3]);
  });

  it("are powers of ten of a logarithmic axis, with 2 and 5 over few decades", () => {
    expect(logTicks(60, 17000)).toEqual([100, 200, 500, 1000, 2000, 5000, 10000]);
    expect(logTicks(1, 1e6)).toEqual([1, 10, 100, 1e3, 1e4, 1e5, 1e6]);
  });

  it("have short texts", () => {
    expect(tickText(10000)).toBe("10k");
    expect(tickText(0.05)).toBe("0.05");
    expect(tickText(2e6)).toBe("2e6");
    // the ticks of small amounts keep their digits, so two ticks do not read the same
    expect(linearTicks(0, 1.6e-7, 4).map(tickText)).toEqual(["0", "5e-8", "1e-7", "1.5e-7"]);
    expect(tickText(8.98e-8)).toBe("8.98e-8");
    expect(tickText(2.5e6)).toBe("2.5e6");
    expect(tickText(-1.5e-7)).toBe("-1.5e-7");
    expect(tickText(0)).toBe("0");
  });
});

describe("scales", () => {
  it("map a domain to a range and back", () => {
    const x = linearScale([0, 10], [100, 300]);
    expect(x(5)).toBe(200);
    expect(x.invert(300)).toBe(10);
    const y = logScale([1, 100], [200, 0]);
    expect(y(10)).toBeCloseTo(100);
    expect(y.invert(100)).toBeCloseTo(10);
  });

  it("pad a domain, also one of a single value", () => {
    expect(padded(0, 100, 0.1)).toEqual([-10, 110]);
    expect(padded(4, 4)).toEqual([2, 6]);
    expect(padded(0, 0)).toEqual([-1, 1]);
    expect(padded(Number.NaN, 1)).toEqual([0, 1]);
  });
});

describe("paths", () => {
  const x = linearScale([0, 2], [0, 20]);
  const y = linearScale([0, 2], [20, 0]);

  it("draw a line and break it at what is not finite", () => {
    expect(linePath([0, 1, 2], [0, 1, 2], x, y)).toBe("M0.0,20.0L10.0,10.0L20.0,0.0");
    expect(linePath([0, 1, 2], [0, Number.NaN, 2], x, y)).toBe("M0.0,20.0M20.0,0.0");
  });

  it("close a band", () => {
    expect(bandPath([0, 2], [0, 0], [1, 1], x, y)).toBe("M0.0,10.0L20.0,10.0L20.0,20.0L0.0,20.0Z");
    expect(bandPath([], [], [], x, y)).toBe("");
  });

  it("find the nearest value", () => {
    expect(nearest([100, 200, 400], 290)).toBe(1);
    expect(nearest([100, 200, 400], 1e9)).toBe(2);
  });
});

describe("signalFraction", () => {
  /** An ECF of `n` evaluations whose magnitude is 1 up to `last` and 0 after it. */
  const ecf = (n: number, last: number) =>
    Array.from({ length: 2 * n }, (_, i) => (i % 2 === 0 && i / 2 <= last ? 1 : 0));

  it("is the part of the domain in which the function is not flat, with a margin", () => {
    expect(signalFraction(ecf(101, 8))).toBeCloseTo(0.11);
    expect(signalFraction(ecf(101, 40))).toBeCloseTo(0.51);
  });

  it("is the whole domain of a function which does not decay", () => {
    expect(signalFraction(ecf(101, 100))).toBe(1);
    expect(signalFraction(ecf(101, 90))).toBe(1);
    expect(signalFraction([1, 0])).toBe(1);
  });

  it("shows a part of a function which is flat from the start", () => {
    expect(signalFraction(ecf(101, 0))).toBe(0.05);
  });
});
