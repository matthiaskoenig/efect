// The examples of the repository (`examples/index.json`), which the build copies into the
// page (`scripts/copy-examples.mjs`).

import {
  isSystemSize,
  type Method,
  type NegativePropensity,
  type SystemSize,
} from "../engine/request";

/** An example: a model with the setup its reproducibility was tested with. */
export interface Example {
  id: string;
  title: string;
  description: string;
  /** The path of the SBML document below the directory of the examples. */
  model: string;
  method: Method;
  /** `negative_propensity` of the index, the error where the index does not name it. */
  negativePropensity: NegativePropensity;
  /** `system_size` of the index, `null` where the index does not name it. */
  systemSize: SystemSize;
  variables: string[];
  end: number;
  steps: number;
  seed: number;
  source: string;
}

const isText = (value: unknown): value is string => typeof value === "string" && value !== "";

function parseExample(value: unknown, at: number): Example {
  const fail = (what: string): never => {
    throw new Error(`The example ${at} of the index has no valid ${what}.`);
  };
  if (typeof value !== "object" || value === null) {
    return fail("entry");
  }
  const entry = value as Record<string, unknown>;
  const text = (name: string): string => {
    const found = entry[name];
    return isText(found) ? found : fail(name);
  };
  const number = (name: string, whole: boolean, least: number): number => {
    const found = entry[name];
    const valid =
      typeof found === "number" &&
      Number.isFinite(found) &&
      found >= least &&
      (!whole || Number.isSafeInteger(found));
    return valid ? found : fail(name);
  };
  const id = text("id");
  if (!/^[A-Za-z0-9_-]+$/u.test(id)) {
    fail("id");
  }
  const model = text("model");
  if (model.startsWith("/") || model.split("/").includes("..") || model.includes(":")) {
    fail("model");
  }
  const method = entry.method;
  if (method !== "gillespie" && method !== "deterministic") {
    return fail("method");
  }
  const negativePropensity = entry.negative_propensity ?? "error";
  if (negativePropensity !== "error" && negativePropensity !== "reverse") {
    return fail("negative_propensity");
  }
  const systemSize = entry.system_size ?? null;
  if (!isSystemSize(systemSize)) {
    return fail("system_size");
  }
  const variables = entry.variables;
  if (!Array.isArray(variables) || variables.length === 0 || !variables.every(isText)) {
    return fail("variables");
  }
  const end = number("end", false, 0);
  if (end === 0) {
    fail("end");
  }
  return {
    id,
    title: text("title"),
    description: typeof entry.description === "string" ? entry.description : "",
    model,
    method,
    negativePropensity,
    systemSize,
    variables,
    end,
    steps: number("steps", true, 1),
    seed: number("seed", true, 0),
    source: typeof entry.source === "string" ? entry.source : "",
  };
}

/** The examples of the text of an index; fails for an index which is not valid. */
export function parseExampleIndex(text: string): Example[] {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new Error("The index of the examples is no JSON.");
  }
  const examples = (parsed as { examples?: unknown } | null)?.examples;
  if (!Array.isArray(examples)) {
    throw new Error("The index of the examples has no list of examples.");
  }
  const parsedExamples = examples.map(parseExample);
  const ids = new Set(parsedExamples.map((example) => example.id));
  if (ids.size !== parsedExamples.length) {
    throw new Error("The index of the examples has an id twice.");
  }
  return parsedExamples;
}

/** The id of the example a link asks for with `?example=ID`, or `null`. */
export function exampleFromQuery(search: string): string | null {
  const id = new URLSearchParams(search).get("example");
  return id === null || id === "" ? null : id;
}

/** Where the build serves the examples from, relative to the page. */
const BASE = `${import.meta.env.BASE_URL}examples/`;

async function fetchText(path: string): Promise<string> {
  const answer = await fetch(`${BASE}${path}`);
  if (!answer.ok) {
    throw new Error(`${path} of the examples did not load (${answer.status}).`);
  }
  return answer.text();
}

let index: Promise<Example[]> | undefined;

/** The examples of the page. */
export function loadExamples(): Promise<Example[]> {
  index ??= fetchText("index.json").then(parseExampleIndex);
  index.catch(() => {
    index = undefined;
  });
  return index;
}

/** The SBML document of an example. */
export function loadExampleModel(example: Example): Promise<string> {
  return fetchText(example.model);
}

/** The report the repository holds of an example, which a curator may test against. */
export async function loadExampleReport(example: Example): Promise<string> {
  return fetchText(`${example.id}/efect_report.json`);
}
