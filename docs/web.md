# The web application

`web/` is the browser application of efect: a single page which tests the reproducibility of
the stochastic simulations of an SBML model and writes its EFECT report (the modeler), and
tests whether an own sample reproduces a report (the curator). Everything runs in the browser;
there is no server and nothing is uploaded.

The stack is the one of [runfrog.de](https://runfrog.de): Vue 3, TypeScript, Vite, Tailwind 4,
Pinia, vue-router and lucide icons, with ESLint, Prettier, Vitest and Playwright. The charts
are SVG components of the page (`src/components/charts`), with no chart library.

## Develop, build, test

```bash
cd web
npm install
npm run dev          # the development server
npm run build        # type check and static site in dist/
npm run preview      # serves dist/
npm run lint         # ESLint and Prettier
npm run typecheck
npm run test:unit    # Vitest: the pure logic
npm run test:e2e     # Playwright: builds, serves and runs the page in Chromium
```

The build needs two artifacts which are no sources of `web/`:

- `js/efect.wasm`, the analysis: `CARGO_TARGET_DIR=/datam2/builds/efect node js/build.mjs`.
- The runtime of sbmlsim-core (`runtime/engine.wasm`, `mathlib.wasm`, `compiler.wasm` of its
  npm package). The released package ships it. While the method of Gillespie is unreleased,
  `package.json` depends on the local worktree
  (`"sbmlsim-core": "file:/datam2/worktrees/sbmlsim-core-ssa/js"`), whose runtime is written by
  a build of its command line: `sbmlsim-core runtime -o js/runtime` in that worktree. With the
  release, the dependency becomes `"sbmlsim-core": "^<version>"` and nothing else changes: the
  page imports `sbmlsim-core`, `sbmlsim-core/compile` and `sbmlsim-core/runtime/*.wasm?url`
  only.

`npm run dev` and `npm run build` first copy the examples of the repository (`examples/`) into
`web/public/examples` (`scripts/copy-examples.mjs`; `npm run examples:check` fails when the
copy is stale). An example is its entry of `examples/index.json`, its model and, when the
repository holds one, its `efect_report.json`, which the curator offers. `?example=ID` opens an
example with its setup.

The site is static and its URLs are relative (`base: "./"`), so it is served from the root of a
domain and from a sub-path of GitHub Pages alike; `VITE_BASE=/efect/ npm run build` sets an
absolute prefix. It needs no COOP or COEP headers: nothing uses shared memory. The content
security policy of `index.html` allows the page's own origin and `wasm-unsafe-eval` only.

## Structure

```
web/src
  engine/    the workers and what talks to them
    request.ts        the simulation request of a setup (as crates/sim builds it)
    plan.ts           the pieces of the replicates, the number of workers
    rpc.ts            requests and answers over a worker, cancellation
    compile.worker.ts compiler of sbmlsim-core: SBML -> model.wasm + model.json
    sim.worker.ts     engine of sbmlsim-core with one prepared request
    efect.worker.ts   efect.wasm: samples, tests, reports
    pool.ts           SimPool: the simulation workers
    efect.ts          EfectClient: the operations of crates/wasm, typed
    session.ts        ModelerRun and CuratorRun: the two workflows
  model/     examples, the description of a model, downloads, number formats
  stores/    Pinia: modeler, curator, settings (theme)
  components/, components/charts/, pages/
```

Only the three workers import an engine (an ESLint rule enforces it), so the thread of the page
never loads or runs WebAssembly.

## Data flow

1. **Open**: the SBML text goes to the compile worker, which answers with `model.wasm` and the
   text of `model.json`. The page reads the states of the model (the choices of the
   variables), whether the model has reactions for Gillespie and the unit of the time from the
   description.
2. **Run** (`ModelerRun.run`): a `SimPool` of `hardwareConcurrency - 1` workers (16 at most)
   loads the model; each worker instantiates its own engine and prepares the same request
   (`selections: ["time", ...variables]`, `output: {times}`, `settings.method`, `seed`). The
   first worker loads alone, so a model the engine refuses (events under Gillespie) fails once,
   with the message of the engine.
3. **Simulate**: the replicate `i` is the point `i` of the prepared request
   (`instance.simulatePrepared(plan, [], i)`), so its values depend on the seed and `i` only,
   never on the worker or the size of a piece. The replicates of a size are cut into pieces of
   a fixed size (`plan.ts`); every worker takes the next piece when it is free and answers with
   a `Float64Array` (replicate, time, variable), whose buffer is transferred. The pool writes
   the pieces into one array in the order of the replicates.
4. **Test**: the array is transferred to the efect worker (`sample_push`, rounded to the
   significant figures) and tested (`modeler_test`). The answer is the test of the size, the
   power law and the next size; the loop simulates the missing replicates until a size is
   accepted or the largest size was tested.
5. **Results**: the report (`modeler_report`), the quantiles and the first replicates for the
   plots come from the efect worker. The sample stays in the worker for the CSV download and
   the ECF of a cell.

The curator (`CuratorRun.run`) validates the report in the module, simulates twice the reported
sample size with the variables and the times of the report (or reads a CSV of another
simulator), and asks the module for the comparison (`compare`) and the ECF of the own sample at
the cell of the largest distance, on the domain of the report.

A run owns its workers. Cancelling terminates them, which is the one way to stop a simulation
or a test under way; the next run starts new ones. The compile worker is kept, so the compiler
loads once.

## Performance

The simulations scale with the cores. The test of a size runs in one worker and is the larger
part of a run: most of the 12 s of the immigration-death example (51 times, 10 982
replicates) are the tests of the five sizes. Running the evaluations of the EFECT error of a
test in several workers needs operations of `crates/wasm` which the module does not have yet
(the evaluations of a range of splits, and a workflow which takes them).
