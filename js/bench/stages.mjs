// The time of the stages of the workflow of a modeler in the WebAssembly module, on one
// thread in Node, for a sample the command line simulated:
//
//   efect simulate examples/seir/model.xml --end 100 --steps 50 -n 11304 -s seir.csv
//   node js/bench/stages.mjs seir.csv [examples/seir/efect_report.json]
//
// The sample holds the replicates of the accepted size at least. With a report the benchmark
// fails when the report of the module is not that one to 1e-12. `--schedule doubling` as the
// last argument measures the schedule of the version 0.1 (its accepted size of seir is 11294),
// whose report is not the committed one. See docs/performance.md.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { load } from "../efect.mjs";

const argv = process.argv.slice(2);
const flag = argv.indexOf("--schedule");
const schedule = flag < 0 ? "pilot" : argv.splice(flag, 2)[1];
const [csvPath, reportPath] = argv;
if (!csvPath || !["pilot", "doubling"].includes(schedule)) {
  console.error("usage: node js/bench/stages.mjs <sample.csv> [efect_report.json] [--schedule pilot|doubling]");
  process.exit(2);
}

/** The header and the values of a sample of the command line: replicate, time, variables. */
function read(path) {
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const variables = lines[0].split(",").slice(2);
  const times = [];
  for (let i = 1; i < lines.length && lines[i].startsWith("0,"); i++) times.push(Number(lines[i].split(",")[1]));
  const values = new Float64Array((lines.length - 1) * variables.length);
  let at = 0;
  for (let i = 1; i < lines.length; i++) {
    const cells = lines[i].split(",");
    for (let v = 0; v < variables.length; v++) values[at++] = Number(cells[v + 2]);
  }
  return { variables, times, values, perReplicate: times.length * variables.length };
}

const stages = { "append and round the sample": 0, "test for reproducibility": 0, "ECFs of the report": 0 };
function timed(stage, run) {
  const started = performance.now();
  const value = run();
  stages[stage] += performance.now() - started;
  return value;
}

const efect = await load(readFileSync(new URL("../efect.wasm", import.meta.url)));
const { variables, times, values, perReplicate } = read(csvPath);
const sample = efect.createSample(variables, times);
const modeler = efect.createModeler({ schedule });
let evaluations = 0;
while (modeler.nextSize !== null) {
  const piece = values.subarray(sample.size * perReplicate, modeler.nextSize * perReplicate);
  assert.equal(piece.length, (modeler.nextSize - sample.size) * perReplicate, "the sample is too small");
  timed("append and round the sample", () => sample.push(piece, { sigFigs: 6 }));
  evaluations += timed("test for reproducibility", () => modeler.test(sample)).test.evaluations;
}
const report = timed("ECFs of the report", () => modeler.report(sample));
if (reportPath) {
  // the sines and cosines of the module are not the ones of a native build to the last bit
  const expected = JSON.parse(readFileSync(reportPath, "utf8"));
  const close = (a, b) => Math.abs(a - b) <= 1e-12;
  assert.equal(report.sampleSize, expected.sampleSize, "another sample size");
  assert.ok(close(report.errorMetricMean, expected.errorMetricMean), "another EFECT error");
  for (const [time, cells] of Object.entries(expected.ecfEvaluations)) {
    for (const [variable, ecf] of Object.entries(cells)) {
      assert.ok(
        ecf.every((value, i) => close(value, report.ecfEvaluations[time][variable][i])),
        `another ECF of ${variable} at the time ${time}`,
      );
    }
  }
}

console.log("| stage [ms] | |\n|---|---:|");
let total = 0;
for (const [stage, ms] of Object.entries(stages)) {
  console.log(`| ${stage} | ${ms.toFixed(1)} |`);
  total += ms;
}
console.log(`| **total** | **${total.toFixed(0)}** |`);
console.log(`| replicates | ${sample.size} |\n| evaluations of the error | ${evaluations} |`);
