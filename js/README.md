# efect-core

`efect-core` tests whether the results of stochastic simulations are reproducible, in a page and in Node.

A stochastic simulation gives other numbers on every run, so its results are reproducible when their distributions are. A modeler simulates a sample of replicates, tests it and publishes a report. A curator simulates a sample of their own and tests it against the report. The package has three tests, each with its own report:

| test | compares | documentation |
|---|---|---|
| `efect` | the empirical characteristic functions of every variable at every time: EFECT, the Empirical Characteristic Function Equality Convergence Test ([Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)) | [EFECT](https://matthiaskoenig.github.io/efect/docs/efect/) |
| `ks` | the empirical distribution functions of every variable at every time, by the test of Kolmogorov and Smirnov | [Distribution functions](https://matthiaskoenig.github.io/efect/docs/ks/) |
| `joint` | whole trajectories through random projections, which also sees how times and variables depend on each other | [Whole trajectories](https://matthiaskoenig.github.io/efect/docs/joint/) |

[The three tests](https://matthiaskoenig.github.io/efect/docs/methods/) compares them.

The package is one WebAssembly module (`efect.wasm`, about 0.9 MiB) with one JavaScript wrapper (`efect.mjs`) and has no dependencies. The module declares no imports, so it has no access to the network, to files or to a clock. It does not simulate: you push the values of replicates from any simulator into a sample. The EFECT reports are the JSON of [libSSR](https://github.com/tjsego/libSSR), the reference implementation.

- Documentation: <https://matthiaskoenig.github.io/efect/docs/javascript/>
- Web application: <https://matthiaskoenig.github.io/efect/> runs the modeler and the curator of SBML models in the browser on this package, with the JavaScript package of [sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core) as its simulator.
- Repository: <https://github.com/matthiaskoenig/efect>, which also holds the command line and the Python package.

## Install

```bash
npm install efect-core
```

The package needs Node 20 or newer, or a browser with the fixed width vectors of WebAssembly: Chrome 91, Firefox 89, Safari 16.4 or newer.

## A modeler and a curator in Node

```js
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { load } from "efect-core";

// the module is a file of the package
const efect = await load(readFileSync(fileURLToPath(import.meta.resolve("efect-core/efect.wasm"))));

// your simulator: `count` replicates of the variable x at the times 0 and 1, here two normal
// values per replicate, as a Float64Array in the order replicate, time, variable
function replicates(count) {
  const normal = () => Math.sqrt(-2 * Math.log(1 - Math.random())) * Math.cos(2 * Math.PI * Math.random());
  return Float64Array.from({ length: 2 * count }, (_, i) => (i % 2 === 0 ? 5 : 10) + normal());
}

// the modeler: the test efect with the schedule pilot (the default): a pilot sample,
// then the size its test predicts
const sample = efect.createSample(["x"], [0, 1]);
const modeler = efect.createModeler();
while (modeler.nextSize !== null) {
  sample.push(replicates(modeler.nextSize - sample.size), { sigFigs: 6 });
  const { test } = modeler.test(sample);
  console.log(test.size, test.statistic.toFixed(3), test.accepted);
}
const report = modeler.report(sample); // the object of the JSON of an EFECT report
console.log("EFECT sample size", report.sampleSize);

// the curator: an independent sample of twice the reported size, tested against the report
const own = efect.createSample(["x"], [0, 1]);
own.push(replicates(2 * report.sampleSize));
const { reproduced, p_value } = efect.compare(report, own);
console.log("reproduced", reproduced, "p-value", p_value.toFixed(3));
```

The run prints the test of every size, the sample size of the report and the result of the curator. The numbers differ from run to run, since the example draws from `Math.random`:

```text
1000 0.195 false
7160 0.072 true
EFECT sample size 3580
reproduced true p-value 1.000
```

`efect.createModeler({ schedule: "doubling" })` selects the schedule `doubling`, which tests the sizes 100, 200 and 400 and then the ones a fitted power law predicts.

## The tests `ks` and `joint`

The sample size of these tests follows from the tolerance and the number of hypotheses, so there is no search, and a curator simulates the reported sample size.

```js
// the test ks: 2 hypotheses, one variable at two times
const sample = efect.createSample(["x"], [0, 1]);
sample.push(replicates(efect.sampleSize(2)), { sigFigs: 6 });
const report = efect.ksReport(sample);

const own = efect.createSample(["x"], [0, 1]);
own.push(replicates(report.sampleSize));
const result = efect.compare(report, own);
console.log(result.test, result.reproduced, result.statistic.toFixed(4));
```

The test `joint` first needs calibration replicates, which scale the variables: see `sample.calibrate()`, `efect.jointProjector` and `efect.jointReport` in the table below and the example in the [documentation](https://matthiaskoenig.github.io/efect/docs/javascript/).

## In a page

A page imports `efect.mjs` and loads the module from a URL. It has to be served over HTTP, since a browser fetches no module from a `file:` URL.

```js
import { load } from "./node_modules/efect-core/efect.mjs";

const efect = await load(new URL("./node_modules/efect-core/efect.wasm", import.meta.url));
```

With a bundler the import is `efect-core`, and the URL of the module is the one the bundler gives an asset, in Vite `import url from "efect-core/efect.wasm?url"`. A call of the module is synchronous and takes as long as its analysis, so a page should call it in a worker.

## The interface

`load(source)` takes a URL, a `Response`, the bytes or a compiled `WebAssembly.Module` and resolves to an `Efect`. The values of replicates are a `Float64Array` in the order replicate, time, variable.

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
| `sample.calibrate()`, `efect.jointProjector(variables, constants, options)`, `efect.jointReport(calibration, sample, options)` | the constants, the plan with its sample size and the report of the test `joint` |
| `efect.compare(report, sample, options)` | the test of a curator for a report of any test: `p_value`, `reproduced`, the worst variable and time or direction |
| `efect.compareSamples(a, b, { test })` | the test `ks` or `joint` of two samples without a report |
| `efect.validateReport(report)` | the summary of a report of any test, or an `EfectError` with the reason |
| `efect.about()` | the versions of the module and of EFECT |

A sample, a modeler and a sampler live in the memory of the module behind a handle; `free()` gives the memory back. A request which the module refuses throws an `EfectError` with the reason as its message.

One module uses one core. To use several cores, a page runs several modules in workers, each with the same replicates and a part of the times; the [documentation](https://matthiaskoenig.github.io/efect/docs/javascript/) lists the calls for this.

`efect.mjs` documents every method with its types (JSDoc).

## License

MIT, see `LICENSE`.

## Citation

Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and reproducible stochastic simulations across disciplines. npj Complexity (2026). <https://doi.org/10.1038/s44260-026-00094-y>
