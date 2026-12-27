// The time of the stages of a modeler run in the built page, as the page measures them
// (the throughput of its results), for examples of the repository:
//
//   npm run build && npm run preview -- --port 4173 &
//   node scripts/page-timings.mjs http://localhost:4173 immigration_death seir bistable
//
// Every example runs three times in Chromium (`--repeat <n>` for another number), on the
// workers the page takes by default (every logical core), and the fastest run is printed
// as a table. The options stand before the URL: `--test ks|joint` runs another test than
// `efect`, `--schedule doubling` the other schedule, and `--json` prints every run, in
// milliseconds, for `scripts/performance_study.py`.

import { chromium } from "@playwright/test";

const argv = process.argv.slice(2);
const options = { test: "efect", schedule: "pilot", repeat: "3", json: false };
while (argv[0]?.startsWith("--")) {
  const name = argv.shift().slice(2);
  if (!(name in options)) {
    console.error(`no option --${name}`);
    process.exit(2);
  }
  options[name] = name === "json" ? true : argv.shift();
}
const [base, ...ids] = argv;
const repeat = Number(options.repeat);
if (!base || ids.length === 0 || !Number.isInteger(repeat) || repeat < 1) {
  console.error(
    "usage: node scripts/page-timings.mjs [--test <test>] [--schedule <schedule>] " +
      "[--repeat <n>] [--json] <url of the page> <example>...",
  );
  process.exit(2);
}
const STAGES = ["compile", "load", "simulation", "analysis"];

const browser = await chromium.launch();
const examples = [];
for (const id of ids) {
  const runs = [];
  for (let i = 0; i < repeat; i++) {
    // a new context: nothing of the run before is compiled or cached in memory
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto(`${base}/?example=${id}`);
    await page.locator("[data-opened]").waitFor();
    if (options.test !== "efect") {
      await page.locator(`[data-test='${options.test}'] input`).check();
    }
    if (options.schedule !== "pilot") {
      await page.locator("[data-advanced]").click();
      await page.locator("[data-schedule]").selectOption(options.schedule);
    }
    await page.locator("[data-run]").click();
    await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
    const text = await page.locator("[data-metric='replicates']").innerText();
    const run = { replicates: Number(text.replace(/\D/gu, "")) };
    for (const stage of STAGES) {
      const seconds = await page.locator(`[data-time='${stage}']`).getAttribute("data-seconds");
      run[stage] = 1000 * Number(seconds);
    }
    run.total = STAGES.reduce((sum, stage) => sum + run[stage], 0);
    run.workers = await page.locator("[data-metric='workers']").innerText();
    run.analysisWorkers = await page.locator("[data-metric='analysis-workers']").innerText();
    await context.close();
    runs.push(run);
  }
  examples.push({ example: id, runs });
}
await browser.close();

if (options.json) {
  // every run of an example, stage by stage
  const out = examples.map(({ example, runs }) => {
    const entry = { example, replicates: runs[0].replicates, workers: runs[0].workers };
    for (const stage of [...STAGES, "total"]) {
      entry[stage] = runs.map((run) => run[stage]);
    }
    return entry;
  });
  console.log(JSON.stringify(out));
} else {
  const best = examples.map(({ runs }) => runs.reduce((a, b) => (b.total < a.total ? b : a)));
  const row = (label, cell) => console.log(`| ${label} | ${best.map(cell).join(" | ")} |`);
  console.log(`| stage [ms] | ${ids.join(" | ")} |`);
  console.log(`|---|${ids.map(() => "---:").join("|")}|`);
  for (const stage of STAGES) {
    row(stage, (run) => run[stage].toFixed(0));
  }
  row("**total**", (run) => `**${run.total.toFixed(0)}**`);
  row("replicates", (run) => String(run.replicates));
  row("simulation workers", (run) => run.workers);
  row("analysis workers", (run) => run.analysisWorkers);
}
