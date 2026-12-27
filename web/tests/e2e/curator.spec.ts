import { expect, test } from "@playwright/test";

test("a curator reproduces the report of an example with another seed", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") {
      errors.push(message.text());
    }
  });
  page.on("pageerror", (error) => errors.push(error.message));

  await page.goto("/#/curator");
  await expect(page.locator("[data-run]")).toBeDisabled();
  await expect(page.locator("[data-problem]")).toContainText("report");

  // the report the repository holds of the example, and its model
  await page.locator("[data-curator-example]").selectOption("immigration_death");
  await expect(page.locator("[data-report]")).toContainText("efect_report.json");
  await expect(page.locator("[data-report-test]")).toHaveText("EFECT");
  await expect(page.locator("[data-opened]")).toContainText("immigration_death");
  // not the seed of the modeler, which would repeat the replicates of the report
  await expect(page.getByLabel("Seed")).toHaveValue("1");

  await page.locator("[data-run]").click();
  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");
  await expect(verdict).toContainText("The report is reproduced");
  expect(Number(await page.locator("[data-fact='error']").innerText())).toBeLessThan(0.2);
  // the throughput of the test: twice the reported sample size was simulated
  const replicates = await page.locator("[data-metrics] [data-metric='replicates']").innerText();
  expect(Number(replicates.replace(/\D/gu, ""))).toBe(10176);
  await expect(page.locator("[data-metrics] [data-metric='rate']")).toHaveText(/\d/u);
  await expect(page.locator("[data-metrics] [data-metric='firings']")).toHaveText(/M$/u);
  await expect(page.locator("[data-metrics] [data-time='simulation']")).toHaveText(/(ms|s)$/u);
  await expect(page.locator("[data-metrics] [data-time='analysis']")).toHaveText(/(ms|s)$/u);
  // the marks of the times fill the bar, also for a run of less than a second
  const bar = page.locator("[data-metrics] [role='img']");
  const [track, marks] = await bar.evaluate((element) => [
    element.getBoundingClientRect().width,
    [...element.children].reduce((sum, mark) => sum + mark.getBoundingClientRect().width, 0),
  ]);
  expect(marks).toBeGreaterThan(0.97 * track);
  await expect(page.locator("[data-variable-errors] li")).toHaveCount(1);
  await expect(page.locator("[data-chart='ecf'] svg path")).toHaveCount(4);

  const download = page.waitForEvent("download");
  await page.locator("[data-download='comparison']").click();
  expect((await download).suggestedFilename()).toBe("immigration_death.efect_comparison.json");
  expect(errors).toEqual([]);
});

test("a file which is no report is refused with the reason", async ({ page }) => {
  await page.goto("/#/curator");
  await page.locator("[data-drop='report'] input[type='file']").setInputFiles({
    name: "other.json",
    mimeType: "application/json",
    buffer: Buffer.from('{"sampleSize": 3}'),
  });
  await expect(page.locator("[data-report-error]")).toContainText("other.json is no report");
  await expect(page.locator("[data-run]")).toBeDisabled();
});

test("a curator of an example simulates with the settings of its modeler", async ({ page }) => {
  await page.goto("/#/curator");
  // a model of rate equations of BioModels: the index names its system size, which the
  // report does not hold
  await page.locator("[data-curator-example]").selectOption("banerjee2008");
  await expect(page.locator("[data-opened]")).toContainText("banerjee2008");
  await expect(page.getByLabel("System size")).toHaveValue("200");
  await expect(page.getByLabel("Fire a negative kinetic law in reverse")).not.toBeChecked();
  await expect(page.getByLabel("Seed")).toHaveValue("1");
  await page.locator("[data-run]").click();
  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");
  await expect(verdict).toContainText("The report is reproduced");

  // the net rates of the cell cycle model fire in reverse
  await page.locator("[data-curator-example]").selectOption("liu2012");
  await expect(page.locator("[data-opened]")).toContainText("liu2012");
  await expect(page.getByLabel("System size")).toHaveValue("10");
  await expect(page.getByLabel("Fire a negative kinetic law in reverse")).toBeChecked();
});
