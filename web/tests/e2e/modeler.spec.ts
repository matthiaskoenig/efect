import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { type Page, expect, test } from "@playwright/test";

/** Everything the page writes to the console as an error, which a test expects none of. */
function consoleErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") {
      errors.push(message.text());
    }
  });
  page.on("pageerror", (error) => errors.push(error.message));
  return errors;
}

test("an example runs to a reproducible verdict and its report downloads", async ({ page }) => {
  const errors = consoleErrors(page);
  await page.goto("/?example=immigration_death");

  // the link opens the example with its setup
  await expect(page.locator("[data-opened]")).toContainText("immigration_death");
  await expect(page.locator("[data-method='gillespie'] input")).toBeChecked();
  await expect(page.locator("[data-variable='X'] input")).toBeChecked();
  await expect(page.getByLabel("Steps")).toHaveValue("50");

  await page.locator("[data-run]").click();
  await expect(page.locator("[data-progress]")).toBeVisible();

  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");
  await expect(verdict).toContainText("Reproducible with");

  // the sizes of the tests grow up to the accepted one, which the plot and the table show
  const rows = page.locator("[data-tests] tbody tr");
  expect(await rows.count()).toBeGreaterThanOrEqual(3);
  await expect(rows.last()).toContainText("accepted");
  await expect(page.locator("[data-chart='error'] svg[role='img']")).toBeVisible();
  await expect(page.locator("[data-trajectory='X'] svg[role='img']")).toBeVisible();
  await expect(page.locator("[data-chart='ecf'] svg path").first()).toBeVisible();

  // the throughput of the run: what was counted and measured, consistent with the verdict
  const metric = async (name: string) =>
    (await page.locator(`[data-metrics] [data-metric='${name}']`).innerText()).trim();
  const whole = (text: string) => Number(text.replace(/\D/gu, ""));
  const replicates = whole(await metric("replicates"));
  expect(replicates).toBe(whole(await page.locator("[data-fact='size']").innerText()));
  expect(whole(await metric("values"))).toBe(replicates * 51);
  expect(whole(await metric("rate"))).toBeGreaterThan(0);
  // a replicate of the example fires several hundred reactions: millions in all
  expect(await metric("firings")).toMatch(/^\d+(\.\d+)?M$/u);
  expect(await metric("firing-rate")).toMatch(/^\d+(\.\d+)?[MB]$/u);
  expect(whole(await metric("workers"))).toBeGreaterThanOrEqual(1);
  expect(whole(await metric("analysis-workers"))).toBeGreaterThanOrEqual(1);
  for (const stage of ["compile", "load", "simulation", "analysis"]) {
    await expect(page.locator(`[data-metrics] [data-time='${stage}']`)).toHaveText(
      /^\d+(\.\d+)? (ms|s)$/u,
    );
  }
  await expect(page.locator("[data-metrics] [data-metric='time']")).toHaveText(/^\d+\.\d+ s$/u);

  const download = page.waitForEvent("download");
  await page.locator("[data-download='report']").click();
  const file = await download;
  expect(file.suggestedFilename()).toBe("immigration_death.efect_report.json");
  const report = JSON.parse(await readFile(await file.path(), "utf8")) as {
    variableNames: string[];
    simulationTimes: number[];
    sampleSize: number;
    errorMetricMean: number;
  };
  expect(report.variableNames).toEqual(["X"]);
  expect(report.simulationTimes).toHaveLength(51);
  expect(report.errorMetricMean).toBeLessThan(0.075);
  const size = (await page.locator("[data-fact='half']").innerText()).replace(/\D/gu, "");
  expect(report.sampleSize).toBe(Number(size));
  // the replicates and the halves of the tests are the ones of the command line, which wrote
  // the tests of the example: the accepted size is the same
  const reference = JSON.parse(
    await readFile(
      join(import.meta.dirname, "../../../examples/immigration_death/tests.json"),
      "utf8",
    ),
  ) as { size: number; accepted: boolean }[];
  expect(reference.at(-1)?.accepted).toBe(true);
  expect(2 * report.sampleSize).toBe(reference.at(-1)?.size);

  const tests = page.waitForEvent("download");
  await page.locator("[data-download='tests']").click();
  expect((await tests).suggestedFilename()).toBe("immigration_death.efect_tests.json");

  const sample = page.waitForEvent("download");
  await page.locator("[data-download='sample']").click();
  const csv = await readFile(await (await sample).path(), "utf8");
  expect(csv.startsWith("replicate,time,X\n")).toBe(true);

  expect(errors).toEqual([]);
});

test("a run is cancelled and the setup can be changed", async ({ page }) => {
  const errors = consoleErrors(page);
  await page.goto("/?example=seir");
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-progress]")).toBeVisible();
  // the rate of the simulations is shown while the run goes on
  await expect(page.locator("[data-progress] [data-rate]")).toHaveText(/^\d[\d\u202f.]*$/u);
  await page.locator("[data-cancel]").click();
  await expect(page.locator("[data-progress]")).toBeHidden();
  await expect(page.locator("[data-verdict]")).toBeHidden();
  await expect(page.locator("[data-run]")).toBeEnabled();

  // a setup with a problem says so and does not run
  await page.getByRole("button", { name: "None" }).click();
  await expect(page.locator("[data-problem]")).toContainText("variable");
  await expect(page.locator("[data-run]")).toBeDisabled();
  expect(errors).toEqual([]);
});

test("a model the engine refuses is refused with its reason", async ({ page }) => {
  await page.goto("/");
  // the method of Gillespie does not simulate a model with events
  const sbml = `<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model id="with_event">
<listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
<listOfSpecies><species id="X" compartment="c" initialAmount="0" hasOnlySubstanceUnits="true" boundaryCondition="false" constant="false"/></listOfSpecies>
<listOfParameters><parameter id="k1" value="10" constant="true"/></listOfParameters>
<listOfReactions><reaction id="immigration" reversible="false"><listOfProducts><speciesReference species="X" stoichiometry="1" constant="true"/></listOfProducts><kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>k1</ci></math></kineticLaw></reaction></listOfReactions>
<listOfEvents><event useValuesFromTriggerTime="true"><trigger initialValue="true" persistent="true"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><gt/><ci>X</ci><cn>5</cn></apply></math></trigger><listOfEventAssignments><eventAssignment variable="X"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>0</cn></math></eventAssignment></listOfEventAssignments></event></listOfEvents>
</model></sbml>`;
  await page.locator("[data-step='model'] input[type='file']").setInputFiles({
    name: "with_event.xml",
    mimeType: "application/xml",
    buffer: Buffer.from(sbml),
  });
  await expect(page.locator("[data-opened]")).toContainText("with_event.xml");
  await page.locator("[data-method='gillespie']").click();
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-run-error]")).toContainText("event");

  // what is no SBML is refused before the compiler sees it
  await page
    .locator("[data-step='model'] input[type='file']")
    .setInputFiles({ name: "notes.xml", mimeType: "application/xml", buffer: Buffer.from("<a/>") });
  await expect(page.locator("[data-open-error]")).toContainText("no SBML document");
});
