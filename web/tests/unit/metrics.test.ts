import { describe, expect, it } from "vitest";

import {
  Meter,
  firingsPerSecond,
  replicatesPerSecond,
  totalSeconds,
} from "../../src/engine/metrics";
import { duration, quantity } from "../../src/model/format";

/** A clock a test moves: milliseconds, as `performance.now`. */
function clock(): { now: () => number; pass: (ms: number) => void } {
  let at = 1000;
  return { now: () => at, pass: (ms) => (at += ms) };
}

const SETUP = { compile: 0.5, workers: 3, analysisWorkers: 4, cells: 20, stochastic: true };

describe("Meter", () => {
  it("gives the time between two stages to the first one", () => {
    const { now, pass } = clock();
    const meter = new Meter(SETUP, now);
    pass(70); // before the first stage: the time of no stage
    meter.enter("load");
    pass(250);
    meter.enter("simulation");
    pass(2000);
    meter.count(400, 12_000);
    meter.enter("analysis");
    pass(1000);
    meter.enter("simulation");
    pass(2000);
    meter.count(1000, 30_000);
    meter.enter("analysis");
    pass(500);
    meter.stop();
    pass(900); // after the run
    const metrics = meter.read();
    expect(metrics.seconds).toEqual({ compile: 0.5, load: 0.25, simulation: 4, analysis: 1.5 });
    expect(totalSeconds(metrics)).toBe(6.25);
    expect(metrics.replicates).toBe(1000);
    expect(metrics.values).toBe(20_000);
    expect(metrics.firings).toBe(30_000);
    expect(metrics.workers).toBe(3);
    expect(metrics.analysisWorkers).toBe(4);
    expect(replicatesPerSecond(metrics)).toBe(250);
    expect(firingsPerSecond(metrics)).toBe(7500);
  });

  it("reads the stage under way without ending it", () => {
    const { now, pass } = clock();
    const meter = new Meter(SETUP, now);
    expect(replicatesPerSecond(meter.read())).toBeNull();
    meter.enter("simulation");
    pass(500);
    meter.count(100, 1000);
    expect(meter.read().seconds.simulation).toBe(0.5);
    expect(replicatesPerSecond(meter.read())).toBe(200);
    pass(500);
    meter.count(300, 3000);
    expect(meter.read().seconds.simulation).toBe(1);
    expect(replicatesPerSecond(meter.read())).toBe(300);
    meter.stop();
    meter.stop();
    expect(meter.read().seconds.simulation).toBe(1);
  });

  it("has no firings without a stochastic simulation and no rate without a simulation", () => {
    const { now, pass } = clock();
    const deterministic = new Meter({ ...SETUP, stochastic: false }, now);
    deterministic.enter("simulation");
    pass(1000);
    deterministic.count(50);
    deterministic.stop();
    expect(deterministic.read().firings).toBeNull();
    expect(firingsPerSecond(deterministic.read())).toBeNull();
    expect(replicatesPerSecond(deterministic.read())).toBe(50);

    // the sample of another simulator: read, not simulated
    const read = new Meter(
      { compile: null, workers: 0, analysisWorkers: 2, cells: 6, stochastic: false },
      now,
    );
    read.enter("analysis");
    pass(300);
    read.count(1000);
    read.stop();
    const metrics = read.read();
    expect(metrics.seconds).toEqual({ compile: null, load: 0, simulation: 0, analysis: 0.3 });
    expect(metrics.values).toBe(6000);
    expect(replicatesPerSecond(metrics)).toBeNull();
    expect(totalSeconds(metrics)).toBe(0.3);
  });
});

describe("the numbers of the metrics", () => {
  it("writes a duration in milliseconds below a second", () => {
    expect(duration(0)).toBe("0 ms");
    expect(duration(0.0424)).toBe("42 ms");
    expect(duration(0.9994)).toBe("999 ms");
    expect(duration(0.9996)).toBe("1.00 s");
    expect(duration(3.14159)).toBe("3.14 s");
    expect(duration(12.345)).toBe("12.3 s");
  });

  it("writes a count whole below a million and short above", () => {
    expect(quantity(12.345)).toBe("12.3");
    expect(quantity(2789.4)).toBe("2\u202f789");
    expect(quantity(526_320)).toBe("526\u202f320");
    expect(quantity(9_290_000)).toBe("9.29M");
    expect(quantity(1_161_334_310)).toBe("1.16B");
  });
});
