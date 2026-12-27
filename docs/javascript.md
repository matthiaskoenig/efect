# JavaScript

`js/` is the EFECT analysis as a WebAssembly module with a JavaScript wrapper: the npm package
`efect-core` with the two files `efect.mjs` and `efect.wasm` and their README. It runs in a page
and in Node, and it is what the [web application](in-the-browser.md) computes with.

The module holds the analysis only: samples, the test for reproducibility, the workflow of a
modeler, reports and the test of a curator. It declares no imports, so it reaches no network,
no file and no clock. The simulations are not part of it: a caller pushes the values of
replicates into a sample, from any simulator. The web application simulates them with the
JavaScript package of [sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core) in a pool
of workers.

## Install

```bash
npm install efect-core
```

The package is [`efect-core` on npm](https://www.npmjs.com/package/efect-core). From the
repository it is built with (see [Install](install.md)):

```bash
node js/build.mjs     # js/efect.wasm, about 0.9 MiB
cd js && npm test
```

The module uses the fixed width vectors of WebAssembly: Chrome 91, Firefox 89, Safari 16.4 or
newer, and Node 20 or newer, which is the oldest the package supports.

## Load

```js
// in Node: the bytes of the module, which is a file of the package
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { load } from "efect-core";

const efect = await load(readFileSync(fileURLToPath(import.meta.resolve("efect-core/efect.wasm"))));
```

```js
// in a page: the URL of the module, from where the page serves the two files
import { load } from "./node_modules/efect-core/efect.mjs";

const efect = await load(new URL("./node_modules/efect-core/efect.wasm", import.meta.url));
```

With a bundler the import is `efect-core` and the URL is the one the bundler gives an asset, in
Vite `import url from "efect-core/efect.wasm?url"`. `js/README.md`, the page of the package on
npm, has both as complete examples.

`load` takes a URL, a `Response`, the bytes or a compiled `WebAssembly.Module`. A call of the
module is synchronous and takes as long as its analysis, so a page calls it in a worker.

## A modeler and a curator

The values of replicates are a `Float64Array` in the order replicate, time, variable.

```js
// the modeler: a pilot sample, then the size its test predicts
const sample = efect.createSample(["x"], [0, 1]);
const modeler = efect.createModeler();
while (modeler.nextSize !== null) {
  // `replicates(count, first)`: your simulator
  sample.push(replicates(modeler.nextSize - sample.size, sample.size), { sigFigs: 6 });
  const { test } = modeler.test(sample);
  console.log(test.size, test.statistic.toFixed(4), test.accepted);
}
const report = modeler.report(sample);
console.log(report.sampleSize, report.errorMetricMean.toFixed(4));

// the curator: an independent sample of twice the reported size
const own = efect.createSample(["x"], [0, 1]);
own.push(replicates(2 * report.sampleSize, 1_000_000));
const result = efect.compare(report, own);
console.log(result.reproduced, result.p_value, result.error.toFixed(4));
```

With replicates of normal values at two times, from one seed of a generator, this prints

```text
1000 0.1943 false
7114 0.0737 true
3557 0.0521
true 1 0.0511
```

`report` is the object of the JSON of an EFECT report, as libSSR and the other tools of
`efect` write it ([the fields](efect.md#the-efect-report)). `efect.createModeler({ schedule:
"doubling" })` tests the sizes 100, 200, 400 and then the ones of a fitted power law
([the schedules](efect.md#the-search-for-the-sample-size)).

## The tests of distribution functions

The [tests `ks` and `joint`](methods.md) have no search: their sample size follows from the
tolerance and the number of hypotheses.

```js
// the test ks: 2 cells, one variable at two times
const sample = efect.createSample(["x"], [0, 1]);
sample.push(replicates(efect.sampleSize(2), 0), { sigFigs: 6 });
const report = efect.ksReport(sample); // options: tolerance, alpha, knots, sigFigs
console.log(report.test, report.sampleSize);

const own = efect.createSample(["x"], [0, 1]);
own.push(replicates(report.sampleSize, 1_000_000));
const result = efect.compare(report, own);
console.log(result.reproduced, result.p_value.toFixed(3), result.statistic.toFixed(4));
```

```text
ks 1754
true 0.586 0.0331
```

The test `joint` standardizes with calibration replicates, which are in no sample:

```js
const options = { directions: 64, seed: 0 };
const calibration = efect.createSample(["x"], [0, 1]);
calibration.push(replicates(1000, 0), { sigFigs: 6 });
// the plan of the projection states the sample size
const plan = efect.jointProjector(1, calibration.calibrate(), options);
const sample = efect.createSample(["x"], [0, 1]);
sample.push(replicates(plan.sample_size, 1000), { sigFigs: 6 });
const report = efect.jointReport(calibration, sample, options);
console.log(report.test, report.sampleSize, report.calibrationSize);

const own = efect.createSample(["x"], [0, 1]);
own.push(replicates(report.sampleSize, 1_000_000));
const result = efect.compare(report, own);
console.log(result.reproduced, result.p_value.toFixed(3), result.energy.toFixed(5));
```

```text
joint 3140 1000
true 1.000 0.00074
```

`efect.compare` takes the report of any test and answers with the result of that test
(`result.test`): `reproduced` and `p_value` in every case, and for the tests `ks` and `joint`
the largest difference `statistic` with its upper bound `upper`, `within_tolerance` and
`exceeds_tolerance`, and the two distribution functions which differ most (`worst`, `own`).

## The interface

| call | result |
|---|---|
| `efect.createSample(variables, times)`, `efect.sampleFromCsv(text)` | a `Sample` |
| `sample.push(values, { sigFigs })` | appends replicates, rounded to the significant figures |
| `sample.summary(quantiles)`, `sample.trajectories(count)`, `sample.csv()` | statistics of every cell, the first replicates, the text of the sample |
| `sample.ecf(time, variable, options)` | the ECF of a cell with its final value |
| `efect.test(sample, sampling)` | the test for reproducibility: the evaluations, their mean and standard deviation |
| `efect.createModeler(options)` | a `Modeler`: `nextSize`, `test(sample)`, `accepted`, `tests`, `powerLaw`, `report(sample)` |
| `efect.sampleSize(hypotheses, { tolerance, alpha })` | the sample size of the tests `ks` and `joint` |
| `efect.ksReport(sample, options)` | the report of the test `ks` |
| `sample.calibrate()`, `efect.jointProjector(variables, constants, options)` | the constants of the test `joint`, and the plan of its projection with its sample size |
| `efect.jointReport(calibration, sample, options)` | the report of the test `joint` |
| `efect.edf(values, knots)`, `sample.edf(time, variable, { knots })` | an empirical distribution function |
| `efect.compare(report, sample, options)` | the test of a curator for a report of any test: `p_value`, `reproduced`, the worst variable and time or direction |
| `efect.compareSamples(a, b, { test, directions, seed })` | the test `ks` or `joint` of two samples without a report |
| `efect.validateReport(report)` | the summary of a report of any test, or an `EfectError` with the reason |
| `efect.about()` | the versions of the module and of EFECT |

A sample, a modeler and a sampler live in the memory of the module behind a handle; `free()`
gives the memory back.

### A sample in parts

A page has no shared memory without cross origin isolation, so one module cannot use several
cores. The test for reproducibility is therefore also offered in parts: several modules, each
with the same replicates and a part of the times.

- `efect.createSampler(size, sampling)` holds the sampling; `sample.testIncrement(increment)`
  gives the evaluations of one increment of a part; the largest ones of the parts, evaluation
  by evaluation, go to `sampler.push(errors)`; `modeler.record(sampler)` takes the result.
- `sample.report(...)` reports a part and `efect.mergeReports(parts)` joins the parts.
- `efect.reportPart`, `efect.curatorPrepare`, `efect.curatorDistance` and
  `efect.curatorDecide` do the same for the test of a curator.
- The test `ks` is a test of cells: `sample.ksCells(knots)` of every part go to
  `efect.ksReportOfCells`, and `efect.ksDistances` of every part to `efect.ksDecide`.
- The test `joint` adds up: `sample.project(projector, firstTime)` gives the projections of
  a part, `addProjections` sums the parts exactly, in any order, and
  `efect.jointReportOfParts` and `efect.jointDecide` take the sums.

The numbers are the ones of the test of the whole sample, whatever the number of parts
([why](efect.md#the-test-for-reproducibility)). `web/src/engine/analysis.ts` of the repository
is this protocol over workers.

Every method is documented in `js/efect.mjs`, which is the whole JavaScript side: there is no
generated glue.
