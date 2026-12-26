// The worker which compiles an SBML document with the compiler of sbmlsim-core. The compiler
// is ten megabytes, so it is loaded here, once, on the first document.

import { type Compiler, createCompiler } from "sbmlsim-core/compile";
import compilerUrl from "sbmlsim-core/runtime/compiler.wasm?url";

import { type CompileAnswer, type CompileRequest, reason } from "./messages";

let compiler: Promise<Compiler> | undefined;

async function load(): Promise<Compiler> {
  const answer = await fetch(new URL(compilerUrl, self.location.href));
  if (!answer.ok) {
    throw new Error(`The compiler did not load (${answer.status}).`);
  }
  return createCompiler({ compiler: await answer.arrayBuffer() });
}

self.onmessage = async (event: MessageEvent<CompileRequest>) => {
  const { id, sbml } = event.data;
  let answer: CompileAnswer;
  try {
    compiler ??= load();
    const { wasm, description } = (await compiler).compile(sbml);
    answer = { id, wasm, description: JSON.stringify(description) };
  } catch (error) {
    if (!(error instanceof Error) || error.name !== "CompileError") {
      // a load which failed is tried again
      compiler = undefined;
    }
    answer = { id, error: reason(error) };
  }
  self.postMessage(answer);
};
