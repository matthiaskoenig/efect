// The time of the stages of a modeler run in the built page, as the page measures them
// (the throughput of its results), for examples of the repository:
//
//   npm run build && npm run preview -- --port 4173 &
//   node scripts/page-timings.mjs http://localhost:4173 immigration_death seir bistable
//
// Every example runs three times in Chromium, on the workers the page takes by default (every
// logical core), and the fastest run is printed as a table. `--schedule doubling` before the
// URL measures the schedule of the version 0.1.

import { chromium } from "@playwright/test";

const argv = process.argv.slice(2);
const schedule = argv[0] === "--schedule" ? argv.splice(0, 2)[1] : "pilot";
const [base, ...ids] = argv;
if (!base || ids.length === 0) {
  console.error("usage: node scripts/page-timings.mjs <url of the page> <example>...");
  process.exit(2);
}
const STAGES = ["compile", "load", "simulation", "analysis"];
const REPEAT = 3;

const browser = await chromium.launch();
const runs = [];
for (const id of ids) {
  let best;
  for (let i = 0; i < REPEAT; i++) {
    // a new context: nothing of the run before is compiled or cached in memory
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto(`${base}/?example=${id}`);
    await page.locator("[data-opened]").waitFor();
    if (schedule !== "pilot") {
      await page.locator("[data-advanced]").click();
      await page.locator("[data-schedule]").selectOption(schedule);
    }
    await page.locator("[data-run]").click();
    await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
    const run = { replicates: await page.locator("[data-metric='replicates']").innerText() };
    for (const stage of STAGES) {
      run[stage] = Number(
        await page.locator(`[data-time='${stage}']`).getAttribute("data-seconds"),
      );
    }
    run.total = STAGES.reduce((sum, stage) => sum + run[stage], 0);
    run.workers = await page.locator("[data-metric='workers']").innerText();
    run.analysisWorkers = await page.locator("[data-metric='analysis-workers']").innerText();
    await context.close();
    if (best === undefined || run.total < best.total) {
      best = run;
    }
  }
  runs.push(best);
}
await browser.close();

const row = (label, cell) => console.log(`| ${label} | ${runs.map(cell).join(" | ")} |`);
console.log(`| stage [ms] | ${ids.join(" | ")} |`);
console.log(`|---|${ids.map(() => "---:").join("|")}|`);
for (const stage of STAGES) {
  row(stage, (run) => (1000 * run[stage]).toFixed(0));
}
row("**total**", (run) => `**${(1000 * run.total).toFixed(0)}**`);
row("replicates", (run) => run.replicates.replace(/\D/gu, ""));
row("simulation workers", (run) => run.workers);
row("analysis workers", (run) => run.analysisWorkers);
