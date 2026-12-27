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
node js/build.mjs     # js/efect.wasm, about 0.6 MiB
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
// the modeler: grow the sample until it is reproducible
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
100 0.6129 false
200 0.4572 false
400 0.3006 false
3200 0.1097 false
7450 0.0712 true
3725 0.0506
true 0.8231098430813124 0.0585
```

`report` is the object of the JSON of an EFECT report, as libSSR and the other tools of
`efect` write it ([the fields](efect.md#the-efect-report)).

## The interface

| call | result |
|---|---|
| `efect.createSample(variables, times)`, `efect.sampleFromCsv(text)` | a `Sample` |
| `sample.push(values, { sigFigs })` | appends replicates, rounded to the significant figures |
| `sample.summary(quantiles)`, `sample.trajectories(count)`, `sample.csv()` | statistics of every cell, the first replicates, the text of the sample |
| `sample.ecf(time, variable, options)` | the ECF of a cell with its final value |
| `efect.test(sample, sampling)` | the test for reproducibility: the evaluations, their mean and standard deviation |
| `efect.createModeler(options)` | a `Modeler`: `nextSize`, `test(sample)`, `accepted`, `tests`, `powerLaw`, `report(sample)` |
| `efect.compare(report, sample, options)` | the test of a curator: `error`, `p_value`, `reproduced`, the worst variable and time |
| `efect.validateReport(report)` | the summary of a report, or an `EfectError` with the reason |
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

The numbers are the ones of the test of the whole sample, whatever the number of parts
([why](efect.md#the-test-for-reproducibility)). `web/src/engine/analysis.ts` of the repository
is this protocol over workers.

Every method is documented in `js/efect.mjs`, which is the whole JavaScript side: there is no
generated glue.
