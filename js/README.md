# efect-core

The reproducibility of stochastic simulations with EFECT, the Empirical Characteristic Function Equality Convergence Test ([Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)), in a page and in Node.

A stochastic simulation gives other numbers on every run, so its results are reproducible when their distributions are. EFECT tests that on the empirical characteristic functions of a sample of replicates:

- A **modeler** grows a sample until two halves of it agree (EFECT error: mean plus three standard deviations below 0.075) and publishes an **EFECT report**.
- A **curator** simulates a sample of their own and tests it against the report.

Beside EFECT the package has two tests of empirical distribution functions with reports of their own: `ks`, the test of Kolmogorov and Smirnov of every variable at every time, and `joint`, a test of whole trajectories through random projections, which also sees how times and variables depend on each other.

`efect-core` is that analysis as one WebAssembly module (`efect.wasm`, about 0.9 MiB) with one JavaScript wrapper (`efect.mjs`). It has no dependencies and no generated glue, and the module declares no imports, so it reaches no network, no file and no clock. The simulations are not part of it: a caller pushes the values of replicates from any simulator into a sample. The reports are the JSON of [libSSR](https://github.com/tjsego/libSSR), the reference implementation.

- **Documentation**: <https://matthiaskoenig.github.io/efect/docs/javascript/>
- **Web application**: <https://matthiaskoenig.github.io/efect/> runs the modeler and the curator of SBML models in the browser on this package, with the JavaScript package of [sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core) as its simulator.
- **Repository**: <https://github.com/matthiaskoenig/efect>, which also holds the command line and the Python package.

## Install

```bash
npm install efect-core
```

The module uses the fixed width vectors of WebAssembly: Chrome 91, Firefox 89, Safari 16.4 or newer, Node 20 or newer.

## In Node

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

// the modeler: a pilot sample, then the size its test predicts, until two halves agree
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

A run prints the test of every size, the size of the report and the answer of the curator. The numbers differ from run to run, since the example draws from `Math.random`:

```text
1000 0.195 false
7160 0.072 true
EFECT sample size 3580
reproduced true p-value 1.000
```

## In a page

A page loads the two files from where it serves them, here straight from `node_modules`:

```html
<!doctype html>
<meta charset="utf-8">
<title>efect-core</title>
<pre id="out"></pre>
<script type="module">
  import { load } from "./node_modules/efect-core/efect.mjs";

  // a URL: the module is fetched and compiled
  const efect = await load(new URL("./node_modules/efect-core/efect.wasm", import.meta.url));

  const normal = () => Math.sqrt(-2 * Math.log(1 - Math.random())) * Math.cos(2 * Math.PI * Math.random());
  const replicates = (count) =>
    Float64Array.from({ length: 2 * count }, (_, i) => (i % 2 === 0 ? 5 : 10) + normal());

  const sample = efect.createSample(["x"], [0, 1]);
  const modeler = efect.createModeler();
  while (modeler.nextSize !== null) {
    sample.push(replicates(modeler.nextSize - sample.size), { sigFigs: 6 });
    modeler.test(sample);
  }
  const report = modeler.report(sample);
  document.querySelector("#out").textContent =
    `reproducible with ${report.sampleSize} replicates, EFECT error ${report.errorMetricMean.toFixed(3)}`;
</script>
```

The page shows a line such as `reproducible with 3692 replicates, EFECT error 0.051`. It has to be served over HTTP (`npx serve`, `python3 -m http.server`), since a browser fetches no module from a `file:` URL.

With a bundler the import is `efect-core` and the URL of the module is the one the bundler gives an asset, in Vite `import url from "efect-core/efect.wasm?url"`.

A call of the module is synchronous and takes as long as its analysis, which is seconds for a large sample, so a page calls it in a worker.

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

A sample, a modeler and a sampler live in the memory of the module behind a handle; `free()` gives the memory back. A request the module refuses throws an `EfectError` whose message is the reason.

A page has no shared memory without cross origin isolation, so one module cannot use several cores. The test is therefore also offered in parts, for several modules in workers which each hold the same replicates and a part of the times: `efect.createSampler`, `sample.testIncrement`, `sampler.push`, `modeler.record`, `sample.report`, `efect.mergeReports`, and `efect.reportPart`, `efect.curatorPrepare`, `efect.curatorDistance` and `efect.curatorDecide` for the curator; `sample.ksCells`, `efect.ksReportOfCells`, `efect.ksDistances` and `efect.ksDecide` for the test `ks`; `sample.project`, `addProjections`, `efect.jointReportOfParts`, `efect.jointDistances` and `efect.jointDecide` for the test `joint`. The numbers are the ones of the test of the whole sample, whatever the number of parts.

Every method is documented in `efect.mjs` with its types (JSDoc), and the [documentation](https://matthiaskoenig.github.io/efect/docs/javascript/) has the methods and the fields of the reports.

## License

MIT, see `LICENSE`.

## Citation

Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and reproducible stochastic simulations across disciplines. npj Complexity (2026). <https://doi.org/10.1038/s44260-026-00094-y>
