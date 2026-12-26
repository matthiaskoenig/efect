// Builds the release module and copies it beside the wrapper:
//
//   node js/build.mjs
//
// The module is a build artifact and is not committed: what is committed is the source it is
// built from. Whatever publishes or deploys the wrapper builds it first.

import { execFileSync } from "node:child_process";
import { copyFileSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(HERE, "..");
const MODULE = "efect_wasm.wasm";
const AS = "efect.wasm";

execFileSync(
  "cargo",
  ["build", "-p", "efect-wasm", "--release", "--target", "wasm32-unknown-unknown"],
  { cwd: ROOT, stdio: "inherit" },
);

/** Where cargo puts its output, which is not always `target/` of the workspace. */
function targetDirectory() {
  const metadata = execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
    cwd: ROOT,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  return JSON.parse(metadata).target_directory;
}

const built = path.join(targetDirectory(), "wasm32-unknown-unknown", "release", MODULE);
const destination = path.join(HERE, AS);
copyFileSync(built, destination);
const { size } = statSync(destination);
console.log(`js/${AS}: ${size} bytes (${(size / 1048576).toFixed(2)} MiB)`);

// the license npm shows beside the package is the one of the repository
copyFileSync(path.join(ROOT, "LICENSE"), path.join(HERE, "LICENSE"));
