import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { afterAll, describe, expect, it } from "vitest";

import { copyExamples } from "../../scripts/copy-examples.mjs";
import { exampleFromQuery, parseExampleIndex } from "../../src/model/examples";

const entry = {
  id: "immigration_death",
  title: "Immigration and death",
  description: "A species with a constant production and a first order loss.",
  model: "immigration_death/model.xml",
  method: "gillespie",
  variables: ["X"],
  end: 50,
  steps: 50,
  seed: 0,
  source: "efect",
};
const index = (...examples: unknown[]) => JSON.stringify({ examples });

describe("parseExampleIndex", () => {
  it("reads the examples of an index", () => {
    expect(parseExampleIndex(index(entry))).toEqual([
      { ...entry, negativePropensity: "error", systemSize: null },
    ]);
  });

  it("reads the negative propensity of an example, the error by default", () => {
    const [reverse] = parseExampleIndex(index({ ...entry, negative_propensity: "reverse" }));
    expect(reverse?.negativePropensity).toBe("reverse");
    const [named] = parseExampleIndex(index({ ...entry, negative_propensity: "error" }));
    expect(named?.negativePropensity).toBe("error");
    expect(() => parseExampleIndex(index({ ...entry, negative_propensity: "clamp" }))).toThrow(
      /negative_propensity/,
    );
  });

  it("reads the system size of an example, none by default", () => {
    const [scaled] = parseExampleIndex(index({ ...entry, system_size: 1e10 }));
    expect(scaled?.systemSize).toBe(1e10);
    for (const system_size of [0, -200, "200", true]) {
      expect(() => parseExampleIndex(index({ ...entry, system_size }))).toThrow(/system_size/);
    }
  });

  it("reads the index of the repository", async () => {
    const text = await readFile(join(import.meta.dirname, "../../../examples/index.json"), "utf8");
    const examples = parseExampleIndex(text);
    expect(examples.length).toBeGreaterThan(0);
    expect(examples.map((example) => example.id)).toContain("immigration_death");
  });

  it("refuses what is no index", () => {
    expect(() => parseExampleIndex("<html>")).toThrow(/no JSON/);
    expect(() => parseExampleIndex("{}")).toThrow(/no list/);
    expect(() => parseExampleIndex("null")).toThrow(/no list/);
  });

  it("names the field of an entry which is not valid", () => {
    expect(() => parseExampleIndex(index({ ...entry, method: "tau" }))).toThrow(/method/);
    expect(() => parseExampleIndex(index({ ...entry, variables: [] }))).toThrow(/variables/);
    expect(() => parseExampleIndex(index({ ...entry, steps: 0 }))).toThrow(/steps/);
    expect(() => parseExampleIndex(index({ ...entry, end: 0 }))).toThrow(/end/);
    expect(() => parseExampleIndex(index({ ...entry, seed: -1 }))).toThrow(/seed/);
    expect(() => parseExampleIndex(index({ ...entry, title: "" }))).toThrow(/title/);
  });

  it("refuses a model outside the examples", () => {
    expect(() => parseExampleIndex(index({ ...entry, model: "../secret.xml" }))).toThrow(/model/);
    expect(() => parseExampleIndex(index({ ...entry, model: "https://x/y.xml" }))).toThrow(/model/);
    expect(() => parseExampleIndex(index({ ...entry, id: "a/b" }))).toThrow(/id/);
  });

  it("refuses an id twice", () => {
    expect(() => parseExampleIndex(index(entry, entry))).toThrow(/twice/);
  });
});

describe("exampleFromQuery", () => {
  it("reads ?example=", () => {
    expect(exampleFromQuery("?example=seir")).toBe("seir");
    expect(exampleFromQuery("?x=1&example=chain")).toBe("chain");
  });

  it("is null without one", () => {
    expect(exampleFromQuery("")).toBeNull();
    expect(exampleFromQuery("?example=")).toBeNull();
  });
});

describe("copyExamples", () => {
  const made: string[] = [];
  afterAll(() => Promise.all(made.map((directory) => rm(directory, { recursive: true }))));

  it("copies the index, the models and the reports, and checks them", async () => {
    const target = await mkdtemp(join(import.meta.dirname, "../../node_modules/.examples-"));
    made.push(target);
    expect(await copyExamples({ check: true, target })).toContain("index.json");
    const written = await copyExamples({ target });
    expect(written).toContain("immigration_death/model.xml");
    expect(await copyExamples({ check: true, target })).toEqual([]);

    await writeFile(join(target, "immigration_death/model.xml"), "stale");
    expect(await copyExamples({ check: true, target })).toEqual(["immigration_death/model.xml"]);
  });

  it("reports a source without an index", async () => {
    const stale = await copyExamples({
      check: true,
      source: "/nonexistent",
      target: "/nonexistent",
    });
    expect(stale[0]).toMatch(/index.json is not in/);
  });
});
