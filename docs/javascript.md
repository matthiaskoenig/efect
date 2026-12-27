# JavaScript

With the npm package `efect-core` you run the analysis of efect in a page and in Node: the
tests `efect`, `ks` and `joint`, the workflow of a modeler, the reports and the test of a
curator. The [Web application](in-the-browser.md) computes with this package.

The package is a WebAssembly module (`efect.wasm`) with a JavaScript wrapper (`efect.mjs`).
The module declares no imports, so it has no access to the network, to files or to a clock.
It does not simulate: you push the values of replicates from any simulator into a sample.
`efect.sampleFromCsv` reads the file of a sample which another tool wrote, and
`efect.compare` tests it against a report of the Python package or the command line
([External simulators](external.md#files-and-the-command-line)).

## Install

```bash
npm install efect-core
```

The package is [`efect-core` on npm](https://www.npmjs.com/package/efect-core). It needs
Node 20 or newer, or a browser with the fixed width vectors of WebAssembly: Chrome 91,
Firefox 89, Safari 16.4 or newer. [Install](install.md) describes the build from the
repository.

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

With a bundler the import is `efect-core`, and the URL is the one the bundler gives an
asset, in Vite `import url from "efect-core/efect.wasm?url"`.

`load` takes a URL, a `Response`, the bytes or a compiled `WebAssembly.Module`. A call of
the module is synchronous and takes as long as its analysis, so a page should call it in a
worker.

## Modeler and curator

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

`report` is the object of the JSON of an EFECT report
([The EFECT report](efect.md#the-efect-report)). The modeler uses the schedule `pilot` by
default; `efect.createModeler({ schedule: "doubling" })` selects the schedule `doubling`
([the schedules](efect.md#the-search-for-the-sample-size)).

## The tests `ks` and `joint`

The sample size of the tests `ks` and `joint` follows from the tolerance and the number of
hypotheses ([The three tests](methods.md)), so there is no search.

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

The test `joint` scales the variables with calibration replicates, which belong to no
sample:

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

`efect.compare` takes the report of any test, and `result.test` names the test. Every
result has `reproduced` and `p_value`. The results of the tests `ks` and `joint` also have
the largest difference `statistic` with its upper bound `upper`, `within_tolerance` and
`exceeds_tolerance` ([two statements](ks.md#two-statements-the-decision-and-the-tolerance)).

## The interface

| call | result |
|---|---|
| `efect.createSample(variables, times)`, `efect.sampleFromCsv(text)` | a `Sample` |
| `sample.push(values, { sigFigs })` | appends replicates, rounded to the significant figures |
| `sample.summary(quantiles)`, `sample.trajectories(count)`, `sample.csv()` | statistics of every cell, the first replicates, the text of the sample |
| `sample.ecf(time, variable, options)` | the ECF of a cell with its final value |
| `efect.test(sample, sampling)` | the test for reproducibility: the evaluations of the EFECT error, their mean and standard deviation |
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

A sample, a modeler and a sampler live in the memory of the module behind a handle;
`free()` gives the memory back. A request which the module refuses throws an `EfectError`
with the reason as its message. `js/efect.mjs` documents every method with its types
(JSDoc).

### A sample in parts

One module uses one core. To use several cores, a page runs several modules in workers,
each with the same replicates and a part of the times, and combines their results. The
numbers are the ones of the test of the whole sample, whatever the number of parts
([The test for reproducibility](efect.md#the-test-for-reproducibility)).

| test | calls |
|---|---|
| `efect`, modeler | `efect.createSampler(size, sampling)`, `sample.testIncrement(increment)`, `sampler.push(errors)`, `modeler.record(sampler)`, `sample.report(...)`, `efect.mergeReports(parts)` |
| `efect`, curator | `efect.reportPart`, `efect.curatorPrepare`, `efect.curatorDistance`, `efect.curatorDecide` |
| `ks` | `sample.ksCells(knots)`, `efect.ksReportOfCells`, `efect.ksDistances`, `efect.ksDecide` |
| `joint` | `sample.project(projector, firstTime)`, `addProjections`, `efect.jointReportOfParts`, `efect.jointDistances`, `efect.jointDecide` |

`web/src/engine/analysis.ts` of the repository uses these calls over workers.
