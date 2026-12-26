import js from "@eslint/js";
import globals from "globals";
import prettier from "eslint-config-prettier";
import pluginVue from "eslint-plugin-vue";
import tseslint from "typescript-eslint";

// The page is a thin layer over two WebAssembly engines, and only the workers of src/engine
// may load them. Anything else reaching an engine would put a second instance of megabytes
// on the thread which draws the page.
const MESSAGE = "Only the workers of src/engine load an engine. Use the session instead.";
const ENGINES_IN_WORKERS = {
  files: ["src/**/*.{ts,vue}"],
  ignores: ["src/engine/*.worker.ts", "src/types/*.d.ts"],
  rules: {
    "no-restricted-syntax": [
      "error",
      {
        selector: "ImportExpression > Literal[value=/^(sbmlsim-core|efect)($|\\/)/]",
        message: MESSAGE,
      },
    ],
    "no-restricted-imports": [
      "error",
      {
        paths: [
          { name: "sbmlsim-core", message: MESSAGE },
          { name: "efect-core", message: MESSAGE },
        ],
        patterns: [{ group: ["sbmlsim-core/*", "efect-core/*"], message: MESSAGE }],
      },
    ],
  },
};

export default tseslint.config(
  { ignores: ["dist/", "public/examples/", "test-results/", "playwright-report/"] },
  js.configs.recommended,
  {
    files: ["scripts/**/*.mjs", "*.config.{ts,js}"],
    languageOptions: { globals: globals.nodeBuiltin },
  },
  {
    files: ["src/**/*.{ts,vue}"],
    languageOptions: { globals: { ...globals.browser, ...globals.worker } },
  },
  {
    files: ["tests/**/*.ts"],
    languageOptions: { globals: globals.nodeBuiltin },
  },
  tseslint.configs.recommended,
  pluginVue.configs["flat/recommended"],
  {
    files: ["**/*.vue"],
    languageOptions: { parserOptions: { parser: tseslint.parser } },
  },
  ENGINES_IN_WORKERS,
  prettier,
);
