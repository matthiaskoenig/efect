// Takes the screenshots of the documentation (docs/in-the-browser.md) from the built page:
//
//   npm run build && npm run preview -- --port 4173 &
//   node scripts/doc-screenshots.mjs http://localhost:4173
//
// A fixed viewport and the light theme, in Chromium. The images go to docs/images/. They show
// real runs of the examples, so their numbers of time and rate are the ones of the machine.

import { mkdir, readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { chromium } from "@playwright/test";

const base = process.argv[2];
if (!base) {
  console.error("usage: node scripts/doc-screenshots.mjs <url of the page>");
  process.exit(2);
}
const HERE = dirname(fileURLToPath(import.meta.url));
const IMAGES = join(HERE, "..", "..", "docs", "images");
const EXAMPLES = join(HERE, "..", "..", "examples");
await mkdir(IMAGES, { recursive: true });

const browser = await chromium.launch();
const context = await browser.newContext({
  viewport: { width: 1100, height: 900 },
  deviceScaleFactor: 1.5,
  colorScheme: "light",
});
const page = await context.newPage();

/** The image `name` of an element, with a margin around it. */
async function shot(name, locator, margin = 12) {
  await locator.scrollIntoViewIfNeeded();
  const box = await locator.boundingBox();
  if (box === null) {
    throw new Error(`nothing to show for ${name}`);
  }
  // the box is of the viewport, the clip of a full page image is of the page
  const [scrollX, scrollY] = await page.evaluate("[window.scrollX, window.scrollY]");
  await page.screenshot({
    path: join(IMAGES, `${name}.png`),
    fullPage: true,
    clip: {
      x: Math.max(0, box.x + scrollX - margin),
      y: Math.max(0, box.y + scrollY - margin),
      width: box.width + 2 * margin,
      height: box.height + 2 * margin,
    },
  });
  console.log(`docs/images/${name}.png`);
}

/** The section of the results which holds `inner`. */
const section = (inner) =>
  page.locator("[data-step='results'] section", { has: page.locator(inner) }).last();

// The modeler, with the example seir.
await page.goto(`${base}/?example=seir`);
await page.locator("[data-opened]").waitFor();
await shot("modeler-model", page.locator("[data-step='model']"));
await page.locator("[data-advanced]").click();
await shot("modeler-setup", page.locator("[data-step='setup']"));
await page.locator("[data-advanced]").click();

await page.locator("[data-run]").click();
// the simulation of the largest size, which takes long enough to be shown
await page
  .locator("[data-progress]", { hasText: /Simulating \d\d[\d\u202f]{3,} replicates/u })
  .waitFor();
await page.locator("[data-progress] [data-rate]").waitFor();
await page.waitForTimeout(700);
await shot("modeler-running", page.locator("[data-progress]"));

await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
await shot("modeler-verdict", page.locator("[data-verdict]"));
await shot("modeler-downloads", page.locator("[data-download='report']").locator(".."));
await shot("modeler-error", section("[data-chart='error']"));
await shot("modeler-tests", section("[data-tests]"));
await shot("modeler-throughput", section("[data-metrics]"));
await shot("modeler-trajectories", section("[data-trajectory]"));
await page.locator("[data-chart='ecf'] svg path").first().waitFor();
await shot("modeler-ecf", section("[data-chart='ecf']"));

// The curator, with the report of this run and the model, as the page hands them over.
await page.locator("[data-curate]").click();
await page.locator("[data-step='report'] [data-report]").waitFor();
await shot("curator-report", page.locator("[data-step='report']"));
await shot("curator-sample", page.locator("[data-step='sample']"));
await page.locator("[data-run]").click();
await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
await page.locator("[data-chart='ecf'] svg path").first().waitFor();
await shot("curator-reproduced", page.locator("[data-step='results']"));

// A curator whose model is not the reported one: the report of the example immigration_death
// against that model with another rate of the production (k1 = 11 instead of 10).
await page.goto(`${base}/#/curator`);
await page.reload();
await page.locator("[data-curator-example]").selectOption("immigration_death");
await page.locator("[data-opened]").waitFor();
const sbml = await readFile(join(EXAMPLES, "immigration_death", "model.xml"), "utf8");
const changed = sbml.replace('id="k1" value="10"', 'id="k1" value="11"');
if (changed === sbml) {
  throw new Error("the model has no k1 = 10 to change");
}
await page.locator("[data-drop='model'] input[type='file']").setInputFiles({
  name: "immigration_death_k1_11.xml",
  mimeType: "application/xml",
  buffer: Buffer.from(changed),
});
await page.locator("[data-opened]", { hasText: "immigration_death_k1_11.xml" }).waitFor();
await page.locator("[data-run]").click();
await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
await page.locator("[data-chart='ecf'] svg path").first().waitFor();
await shot("curator-not-reproduced", page.locator("[data-step='results']"));

// The tests of distribution functions, with the example bistable, whose variables take many
// values: the functions of its report are compressed.
for (const test of ["ks", "joint"]) {
  await page.goto(`${base}/?example=bistable`);
  await page.reload();
  await page.locator("[data-opened]").waitFor();
  await page.locator(`[data-test='${test}'] input`).check();
  if (test === "ks") {
    await page.locator("[data-advanced]").click();
    await shot("modeler-setup-ks", page.locator("[data-step='setup'] form"));
    await page.locator("[data-advanced]").click();
  }
  await page.locator("[data-run]").click();
  await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
  await shot(`${test}-verdict`, page.locator("[data-verdict]"));
  await page.locator("[data-chart='edf'] svg path").first().waitFor();
  if (test === "ks") {
    await shot("ks-halves", section("[data-chart='edf']:not([data-edf-panel] *)"));
    // a cell whose values spread: z in the middle of the times
    await page.locator("[data-edf-variable]").selectOption({ label: "z" });
    await page.locator("[data-edf-time]").fill("25");
    await shot("ks-edf", section("[data-edf-panel]"));
  }

  await page.locator("[data-curate]").click();
  await page.locator("[data-step='report'] [data-report]").waitFor();
  if (test === "ks") {
    await shot("curator-report-ks", page.locator("[data-step='report'] [data-report]"));
  }
  await page.locator("[data-run]").click();
  await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
  await page.locator("[data-chart='edf'] svg path").first().waitFor();
  await shot(`curator-${test}-reproduced`, page.locator("[data-step='results']"));
}

// A curator of the test ks whose model is not the reported one: the report of the test ks of
// the example immigration_death against the model with k1 = 11.
await page.goto(`${base}/#/curator`);
await page.reload();
await page.locator("[data-drop='report'] input[type='file']").setInputFiles({
  name: "immigration_death.ks_report.json",
  mimeType: "application/json",
  buffer: await readFile(join(EXAMPLES, "immigration_death", "ks_report.json")),
});
await page.locator("[data-step='report'] [data-report]").waitFor();
await page.locator("[data-drop='model'] input[type='file']").setInputFiles({
  name: "immigration_death_k1_11.xml",
  mimeType: "application/xml",
  buffer: Buffer.from(changed),
});
await page.locator("[data-opened]", { hasText: "immigration_death_k1_11.xml" }).waitFor();
await page.locator("[data-run]").click();
await page.locator("[data-verdict]").waitFor({ timeout: 600_000 });
await page.locator("[data-chart='edf'] svg path").first().waitFor();
await shot("curator-ks-not-reproduced", page.locator("[data-step='results']"));

await browser.close();
