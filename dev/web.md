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

- `js/efect.wasm`, the analysis: `node js/build.mjs`.
- The runtime of sbmlsim-core (`runtime/engine.wasm`, `mathlib.wasm`, `compiler.wasm`), which
  its npm package ships: `npm install`. The page imports `sbmlsim-core`,
  `sbmlsim-core/compile` and `sbmlsim-core/runtime/*.wasm?url` only.

`npm run dev` and `npm run build` first copy the examples of the repository (`examples/`) into
`web/public/examples` (`scripts/copy-examples.mjs`; `npm run examples:check` fails when the
copy is stale). An example is its entry of `examples/index.json`, its model and, when the
repository holds one, its `efect_report.json`, which the curator offers. `?example=ID` opens an
example with its setup.

The site is static and its URLs are relative (`base: "./"`), so it is served from the root of a
domain and from a sub-path of GitHub Pages alike; `VITE_BASE=/efect/ npm run build` sets an
absolute prefix. It needs no COOP or COEP headers: nothing uses shared memory. The content
security policy of `index.html` allows the page's own origin and `wasm-unsafe-eval` only.

## Deployment

The application is served by GitHub Pages at
<https://matthiaskoenig.github.io/efect/>, with the documentation under `docs/`
(<https://matthiaskoenig.github.io/efect/docs/>). `scripts/site.sh` builds both into one
directory (`pages/` by default): the content of `web/dist`, the documentation site of
zensical under `docs/` and an empty `.nojekyll`.
The job `site` of `.github/workflows/ci.yml` builds the directory for every push and deploys
it to GitHub Pages for a push to `main`. The header, the footer and the About page link the documentation
relative to the page (`DOCS_URL`), so the links hold under any prefix.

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
    parts.ts          the parts of the times, the merge of the answers of the parts
    efect.ts          EfectClient: the operations of crates/wasm, typed
    analysis.ts       Analysis: the analysis workers, one per part of the times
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
2. **Run** (`ModelerRun.run`): the times are cut into K contiguous parts (`timeParts`), K the
   logical cores but never more than the times. An `Analysis` starts K workers, each with its
   own efect module and an empty sample of the times of its part. A `SimPool` of
   `hardwareConcurrency - 1` workers loads the model; each worker instantiates its own engine
   and prepares the same request (`selections: ["time", ...variables]`, `output: {times}`,
   `settings.method`, `settings.negative_propensity` where it is `"reverse"`,
   `settings.system_size` where one is set, `seed`). The
   first worker loads alone, so a model the engine refuses (a rate rule under Gillespie) fails
   once, with the message of the engine. Simulations and tests
   take turns, so the two kinds of worker share the cores.
3. **Simulate**: the replicate `i` is the point `i` of the prepared request
   (`instance.simulatePrepared(plan, [], i)`), so its values depend on the seed and `i` only,
   never on the worker or the size of a piece. The replicates of a size are cut into pieces of
   a fixed size (`plan.ts`); every worker takes the next piece when it is free and answers with
   one `Float64Array` per part of the times (replicate, time, variable), whose buffers are
   transferred. The pool writes the pieces into one array per part, in the order of the
   replicates, and each array is transferred to the analysis worker of its part
   (`sample_push`, rounded to the significant figures). The page never holds the sample.
4. **Test** (`Analysis.test`): the module of the first analysis worker holds the sampling
   (`sampler_create`) and the workflow of the modeler. For every increment of the sampling
   all K workers evaluate their part at once (`test_increment`); the halves of an evaluation
   depend on the size, the seed and the increment only, so the error of the sample is the
   largest error of the parts, evaluation by evaluation (`mergeErrors`), which the sampling
   takes (`sampler_push`). When it ends, the workflow records it (`modeler_record`) and
   answers with the test of the size, the power law and the next size; the loop simulates the
   missing replicates until a size is accepted or the largest size was tested. The numbers
   are the ones of the test of the whole sample (`modeler_test`), whatever K is.
5. **Results**: every worker reports its part (`report_of_sample`) and the parts are merged
   (`report_merge`). The quantiles and the first replicates for the plots are asked of every
   part and concatenated; the ECF of a cell comes from the worker which holds its time; the
   CSV download is built from the CSV of the parts on demand.

The curator (`CuratorRun.run`) validates the report in the module and simulates twice the
reported sample size with the variables and the times of the report into the same parts. Each
worker gets its part of the report (`report_part`), prepares its part of the sample
(`curator_prepare`) and measures its distance to the report (`curator_distance`); the test for
reproducibility of the prepared sample is sampled over the parts as above, and
`curator_decide` gives the result of `compare` of the whole. A CSV of another simulator is cut
by its times in the page (`splitCsv`); one whose times are not the ones of the report goes to
one worker whole, where the module says what is wrong with it.

The tests of distribution functions (`ModelerRun.ks`, `ModelerRun.joint`) have no loop of
sizes: the size is asked of the module (`sample_size`, `joint_projector`) and simulated into
the same parts. For the test `ks` every worker answers with the cells of its part (`ks_cells`:
the distribution function and the statistic of the halves of every cell) and the first worker
makes the report of all cells (`ks_report`). For the test `joint` the calibration replicates
are simulated first; every worker answers with the constants of its part (`joint_calibrate`)
and sets the sample aside, the first worker plans the projection from all constants
(`joint_projector`), and every worker projects its part of the sample (`joint_project`). The
projections of the parts are sums of numbers on a grid, which add up exactly in any order
(`mergeProjections`), so the report (`joint_report`) is the one of the whole sample. A
curator dispatches on the test of the report (`reportTest`): `ks_distances` per part and
`ks_decide`, or `joint_distances` of the projections of the parts and `joint_decide`.

A run measures itself (`engine/metrics.ts`): a `Meter` holds the stage the run is in (load,
simulation, analysis) and adds the time between two changes to that stage, read from
`performance.now()`, so the stages sum to the time of the run. The compile worker measures
the compilation of the model. The simulation workers answer every piece with the firings the
engine counted for it (`instance.stats().steps`, the method of Gillespie only), which the pool
adds. The progress of a run carries these numbers, so the rate is shown while it runs, and
the results show them as "Throughput" (`RunMetrics.vue`). Nothing is estimated.

A run owns its workers. Cancelling terminates them, which is the one way to stop a simulation
or a test under way; the next run starts new ones. The compile worker is kept, so the compiler
loads once.

## Performance

Timings of the built page in Chromium on a machine of 20 logical cores, modeler runs of the
examples with their setup (51 times), as the page measures them (`scripts/page-timings.mjs`),
against the command line on all cores:

| Example | Page | of it simulation | of it analysis | Command line |
| --- | --- | --- | --- | --- |
| immigration_death (1 variable) | 0.55 s | 0.08 s | 0.30 s | 0.12 s |
| bistable (2 variables) | 1.9 s | 0.29 s | 1.4 s | 1.2 s |
| seir (5 variables) | 6.5 s | 5.3 s | 1.1 s | 4.4 s |

About 0.2 s of a run compile the model and load the engines. A run of the three examples
took 12, 34 and 46 s with the analysis in one worker, and 1.4, 5.9 and 8.9 s with the analysis
in parts of the times before the sums of the halves were optimized. [Performance](../docs/performance.md) has the stages, the
measurements and what was done.

The ECF plot opens on the part of the domain in which the function has not decayed
(`signalFraction`), with a switch to the whole domain.
