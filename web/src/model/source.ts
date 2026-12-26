// A model as the page holds it: the document, what the compiler made of it and what the page
// reads from its description.

import type { CompiledModel } from "../engine/messages";
import { ModelCompiler } from "../engine/session";
import { browserWorkers, type Workers } from "../engine/workers";
import { analysisCount, workerCount } from "../engine/plan";
import { type ModelInfo, describeModel } from "./model";

export interface Model {
  /** The name of the file, or the id of the example. */
  name: string;
  /** Where the document came from, for the reader. */
  origin: string;
  bytes: number;
  compiled: CompiledModel;
  info: ModelInfo;
}

/** The largest document the page reads, 50 MB: a larger file is not an SBML model. */
const MOST_BYTES = 50e6;

let shared: Workers | undefined;
let compiler: ModelCompiler | undefined;

/** The workers of the page. */
export function workers(): Workers {
  const cores = navigator.hardwareConcurrency;
  shared ??= browserWorkers(workerCount(cores), analysisCount(cores));
  return shared;
}

/** Compiles a document; fails with the reason of the compiler. */
export async function openModel(name: string, origin: string, sbml: string): Promise<Model> {
  if (!/<sbml[\s>]/u.test(sbml)) {
    throw new Error(`${name} is no SBML document.`);
  }
  compiler ??= new ModelCompiler(workers());
  const compiled = await compiler.compile(sbml);
  return {
    name,
    origin,
    bytes: new Blob([sbml]).size,
    compiled,
    info: describeModel(compiled.description),
  };
}

/** Reads a file somebody dropped or chose. */
export async function readFile(file: File): Promise<string> {
  if (file.size > MOST_BYTES) {
    throw new Error(`${file.name} is larger than 50 MB.`);
  }
  return file.text();
}
