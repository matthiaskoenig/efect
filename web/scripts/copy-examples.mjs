// Copies the examples of the repository into the build, so the page serves them from its own
// origin and `?example=` needs no network beyond the page itself.
//
//   node scripts/copy-examples.mjs            write them
//   node scripts/copy-examples.mjs --check    fail if what is there is stale
//
// An example is its entry of `examples/index.json`, its SBML document and, when the
// repository holds one, its EFECT report, which the curator of the page tests against.

import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const SOURCE = join(HERE, "..", "..", "examples");
const TARGET = join(HERE, "..", "public", "examples");

/** The report of an example, beside its model. */
const REPORT = "efect_report.json";

async function read(path) {
  try {
    return await readFile(path);
  } catch {
    return undefined;
  }
}

/**
 * Copies the examples and the index the page reads.
 *
 * @param {{check?: boolean, source?: string, target?: string}} [options] with `check`, writes
 *   nothing and reports what is stale
 * @returns {Promise<string[]>} what is missing or different; empty when everything matches
 */
export async function copyExamples({ check = false, source = SOURCE, target = TARGET } = {}) {
  const stale = [];
  const index = await read(join(source, "index.json"));
  if (index === undefined) {
    return [`index.json is not in ${source}`];
  }
  const files = [["index.json", index]];
  for (const example of JSON.parse(index.toString("utf8")).examples) {
    const model = await read(join(source, example.model));
    if (model === undefined) {
      stale.push(`${example.model} is not in ${source}`);
      continue;
    }
    files.push([example.model, model]);
    const report = await read(join(source, example.id, REPORT));
    if (report !== undefined) {
      files.push([`${example.id}/${REPORT}`, report]);
    }
  }
  for (const [name, wanted] of files) {
    const to = join(target, name);
    const found = await read(to);
    if (found === undefined || !found.equals(wanted)) {
      stale.push(name);
      if (!check) {
        await mkdir(dirname(to), { recursive: true });
        await writeFile(to, wanted);
      }
    }
  }
  return stale;
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const check = process.argv.includes("--check");
  const stale = await copyExamples({ check });
  const missing = stale.filter((name) => name.includes(" is not in "));
  if (missing.length > 0 || (check && stale.length > 0)) {
    console.error(`the examples in public/ are stale: ${stale.join(", ")}`);
    console.error("run `npm run examples` to refresh them");
    process.exit(1);
  }
  console.log(
    check ? "the examples in public/ are current" : `wrote the examples to ${TARGET}${sep}`,
  );
}
