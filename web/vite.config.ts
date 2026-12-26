import { execFileSync } from "node:child_process";
import { readFileSync, realpathSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";

import tailwindcss from "@tailwindcss/vite";
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";

const require = createRequire(import.meta.url);

/** The directory of an installed package, with a link to a local package followed. */
function packageDirectory(name: string): string {
  return realpathSync(dirname(require.resolve(`${name}/package.json`)));
}

/** The version an installed package states. */
function packageVersion(name: string): string {
  const text = readFileSync(resolve(packageDirectory(name), "package.json"), "utf8");
  return (JSON.parse(text) as { version: string }).version;
}

/**
 * The commit the footer links: the one the build passes in `VITE_COMMIT`, otherwise the head
 * of the repository. A build with neither leaves it empty and the footer shows the version
 * alone.
 */
function commit(): string {
  const passed = process.env.VITE_COMMIT?.trim();
  if (passed !== undefined && passed !== "") {
    return passed;
  }
  try {
    return execFileSync("git", ["rev-parse", "HEAD"], {
      cwd: import.meta.dirname,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
  } catch {
    return "";
  }
}

// `base` is relative by default, so the build does not depend on the prefix it is served
// under: a custom domain's root and /efect/ of GitHub Pages alike. `VITE_BASE` overrides it
// for a host which needs an absolute prefix.
export default defineConfig({
  base: process.env.VITE_BASE ?? "./",
  define: {
    __APP_VERSION__: JSON.stringify(packageVersion("efect-core")),
    __APP_COMMIT__: JSON.stringify(commit()),
    __SBMLSIM_CORE_VERSION__: JSON.stringify(packageVersion("sbmlsim-core")),
  },
  plugins: [vue(), tailwindcss()],
  // Every worker is a module worker: each imports the modules of its engine as they are
  // published.
  worker: { format: "es" },
  // The engines are plain ES modules beside their WebAssembly modules. A prebundle would
  // move the one away from the other.
  optimizeDeps: { exclude: ["sbmlsim-core", "efect-core"] },
  server: {
    // Local packages are links out of this directory, which the dev server has to be
    // allowed to read.
    fs: {
      allow: [
        import.meta.dirname,
        packageDirectory("efect-core"),
        packageDirectory("sbmlsim-core"),
      ],
    },
  },
  build: {
    target: "es2022",
    // A WebAssembly module is a file of its own, never a data URI in a script.
    assetsInlineLimit: 0,
  },
});
