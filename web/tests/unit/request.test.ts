import { describe, expect, it } from "vitest";

import { type Setup, buildRequest, setupProblem, uniformTimes } from "../../src/engine/request";

const setup: Setup = { method: "gillespie", variables: ["X", "Y"], times: [0, 1, 2], seed: 7 };

describe("uniformTimes", () => {
  it("gives steps + 1 times from 0 to the end", () => {
    expect(uniformTimes(10, 4)).toEqual([0, 2.5, 5, 7.5, 10]);
    expect(uniformTimes(50, 50)).toHaveLength(51);
  });

  it("computes a time as the simulator of the crate does", () => {
    // end * i / steps, not i * (end / steps): the doubles of a report are compared exactly
    expect(uniformTimes(1, 10)[3]).toBe((1 * 3) / 10);
  });

  it("refuses an end or a number of steps which is not positive", () => {
    expect(() => uniformTimes(0, 10)).toThrow();
    expect(() => uniformTimes(10, 0)).toThrow();
    expect(() => uniformTimes(10, 2.5)).toThrow();
  });
});

describe("buildRequest", () => {
  it("selects the time and the variables at the times", () => {
    const request = buildRequest(setup);
    expect(request.selections).toEqual(["time", "X", "Y"]);
    expect(request.output).toEqual({ times: [0, 1, 2] });
    expect(request.start).toBe(0);
    expect(request.end).toBe(2);
    expect(request.seed).toBe(7);
    expect(request.contract).toBe("simulation/1");
  });

  it("names the method of Gillespie and leaves the deterministic one to the default", () => {
    expect((buildRequest(setup).settings as { method?: string }).method).toBe("gillespie");
    const deterministic = buildRequest({ ...setup, method: "deterministic" });
    expect("method" in (deterministic.settings as object)).toBe(false);
  });

  it("refuses a setup with a problem", () => {
    expect(() => buildRequest({ ...setup, variables: [] })).toThrow(/variable/);
  });
});

describe("setupProblem", () => {
  it("accepts a valid setup", () => {
    expect(setupProblem(setup)).toBeNull();
  });

  it("names what is wrong", () => {
    expect(setupProblem({ ...setup, variables: ["X", "X"] })).toMatch(/twice/);
    expect(setupProblem({ ...setup, times: [1, 2] })).toMatch(/times/);
    expect(setupProblem({ ...setup, times: [0, 2, 1] })).toMatch(/times/);
    expect(setupProblem({ ...setup, seed: -1 })).toMatch(/seed/);
    expect(setupProblem({ ...setup, seed: 1.5 })).toMatch(/seed/);
  });
});
