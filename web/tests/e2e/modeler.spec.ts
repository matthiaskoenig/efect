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

  // the pilot and the size it predicts, which the plot and the table show
  await expect(page.locator("[data-test='efect'] input")).toBeChecked();
  const rows = page.locator("[data-tests] tbody tr");
  expect(await rows.count()).toBeGreaterThanOrEqual(2);
  await expect(rows.first()).toContainText("1\u202f000");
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

test("the schedule of doubling tests growing sizes", async ({ page }) => {
  await page.goto("/?example=immigration_death");
  await expect(page.locator("[data-opened]")).toContainText("immigration_death");
  await page.locator("[data-advanced]").click();
  await page.locator("[data-schedule]").selectOption("doubling");
  await expect(page.getByLabel("Initial size")).toHaveValue("100");
  await page.locator("[data-run]").click();
  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");
  const rows = page.locator("[data-tests] tbody tr");
  expect(await rows.count()).toBeGreaterThanOrEqual(4);
  await expect(rows.first()).toContainText("100");
});

for (const { test: name, report, title, functions, curated } of [
  {
    test: "ks",
    report: "ks_report.json",
    title: "Distribution functions",
    functions: 51,
    curated: "Largest difference of every variable",
  },
  {
    test: "joint",
    report: "joint_report.json",
    title: "Joint distribution",
    functions: 65,
    curated: "The directions which differ most",
  },
] as const) {
  test(`the test ${name} writes a report which a curator of the page reproduces`, async ({
    page,
  }) => {
    const errors = consoleErrors(page);
    await page.goto("/?example=immigration_death");
    await expect(page.locator("[data-opened]")).toContainText("immigration_death");
    await page.locator(`[data-test='${name}'] input`).check();
    // the options of the test replace the ones of EFECT
    await page.locator("[data-advanced]").click();
    await expect(page.getByLabel("Tolerance")).toHaveValue("0.05");
    await expect(page.getByLabel("Threshold")).toHaveCount(0);
    await expect(page.getByLabel("Directions")).toHaveCount(name === "joint" ? 1 : 0);

    await page.locator("[data-run]").click();
    const verdict = page.locator("[data-verdict]");
    await expect(verdict).toBeVisible({ timeout: 240_000 });
    await expect(verdict).toHaveAttribute("data-good", "true");
    await expect(verdict).toContainText("Reproducible within a tolerance of 0.05");
    await expect(verdict).toContainText(`${functions} distribution functions`);
    const whole = (text: string) => Number(text.replace(/\D/gu, ""));
    const size = whole(await page.locator("[data-fact='size']").innerText());
    // the size of the test follows from the tolerance and the number of functions
    expect(size).toBe(name === "ks" ? 3050 : 3146);
    expect(Number(await page.locator("[data-fact='halves']").innerText())).toBeLessThan(0.1);

    // no sizes are tested; the halves and a function of the report are drawn
    await expect(page.locator("[data-tests]")).toHaveCount(0);
    await expect(page.locator("[data-download='tests']")).toHaveCount(0);
    await expect(page.locator("[data-chart='edf']")).toHaveCount(2);
    await expect(page.locator("[data-chart='edf']").first().locator("svg path")).toHaveCount(2);
    await expect(page.locator("[data-edf-panel] [data-chart='edf'] svg path")).toHaveCount(1);
    await expect(page.locator("[data-chart='ecf']")).toHaveCount(0);
    await expect(page.locator("[data-trajectory='X'] svg[role='img']")).toBeVisible();
    // the throughput counts the calibration replicates of the test joint too
    const replicates = whole(
      await page.locator("[data-metrics] [data-metric='replicates']").innerText(),
    );
    expect(replicates).toBe(name === "ks" ? size : size + 1000);

    const download = page.waitForEvent("download");
    await page.locator("[data-download='report']").click();
    const file = await download;
    expect(file.suggestedFilename()).toBe(`immigration_death.${report}`);
    const written = JSON.parse(await readFile(await file.path(), "utf8")) as {
      test: string;
      sampleSize: number;
    };
    expect(written).toMatchObject({ test: name, sampleSize: size });
    // the report is the one of the command line, which the repository holds
    const reference = await readFile(
      join(import.meta.dirname, `../../../examples/immigration_death/${report}`),
      "utf8",
    );
    expect(written).toEqual(JSON.parse(reference));

    // the curator of the page takes the report and knows its test
    await page.locator("[data-curate]").click();
    await expect(page.locator("[data-report]")).toContainText(report);
    await expect(page.locator("[data-report-test]")).toHaveText(title);
    await expect(page.locator("[data-curator-size]")).toContainText(
      `Simulates ${size.toLocaleString("en-US").replace(",", "\u202f")} replicates`,
    );
    await expect(page.getByLabel("Seed")).toHaveValue("1");
    await page.locator("[data-run]").click();
    await expect(verdict).toBeVisible({ timeout: 240_000 });
    await expect(verdict).toHaveAttribute("data-good", "true");
    await expect(verdict).toContainText("The report is reproduced");
    await expect(verdict).toContainText(`None of the ${functions} distribution functions`);
    // the difference of exact functions is a number, the one of compressed functions a range
    const difference = await page.locator("[data-fact='statistic']").innerText();
    expect(difference).toMatch(name === "ks" ? /^0\.\d+$/u : /^0\.\d+ to 0\.\d+$/u);
    expect(Number.parseFloat(difference)).toBeLessThan(0.05);
    await expect(page.locator("[data-fact='tolerance']")).toHaveText(
      /^0\.05, (kept|not resolved)$/u,
    );
    await expect(page.getByRole("heading", { name: curated })).toBeVisible();
    await expect(page.locator("[data-variable-errors] li")).toHaveCount(name === "ks" ? 1 : 8);
    await expect(page.locator("[data-chart='edf'] svg path")).toHaveCount(2);
    await expect(page.locator("[data-metrics] [data-metric='replicates']")).toHaveText(
      size.toLocaleString("en-US").replace(",", "\u202f"),
    );
    const comparison = page.waitForEvent("download");
    await page.locator("[data-download='comparison']").click();
    expect((await comparison).suggestedFilename()).toBe(
      `immigration_death.${name}_comparison.json`,
    );
    expect(errors).toEqual([]);
  });
}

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

/** A model of one species `X` with an immigration of the kinetic law `law` (MathML). */
function immigration(id: string, law: string, more = ""): string {
  return `<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model id="${id}">
<listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
<listOfSpecies><species id="X" compartment="c" initialAmount="0" hasOnlySubstanceUnits="true" boundaryCondition="false" constant="false"/></listOfSpecies>
<listOfParameters><parameter id="k1" value="10" constant="true"/></listOfParameters>
<listOfReactions><reaction id="immigration" reversible="false"><listOfProducts><speciesReference species="X" stoichiometry="1" constant="true"/></listOfProducts><kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML">${law}</math></kineticLaw></reaction></listOfReactions>
${more}
</model></sbml>`;
}

async function openFile(page: Page, name: string, sbml: string): Promise<void> {
  await page.locator("[data-step='model'] input[type='file']").setInputFiles({
    name,
    mimeType: "application/xml",
    buffer: Buffer.from(sbml),
  });
  await expect(page.locator("[data-opened]")).toContainText(name);
}

test("a model the engine refuses is refused with its reason", async ({ page }) => {
  await page.goto("/");
  // the method of Gillespie does not simulate a kinetic law which depends on the time
  const time = `<csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/time">t</csymbol>`;
  await openFile(
    page,
    "with_time.xml",
    immigration("with_time", `<apply><times/><ci>k1</ci>${time}</apply>`),
  );
  // the compiler said so: the deterministic method is chosen, and Gillespie names the reason
  await expect(page.locator("[data-method='deterministic'] input")).toBeChecked();
  await expect(page.locator("[data-negative-propensity]")).toBeHidden();
  await expect(page.locator("[data-system-size]")).toBeHidden();
  await page.locator("[data-method='gillespie']").click();
  await expect(page.locator("[data-step='setup']")).toContainText("does not simulate this model");
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-run-error]")).toContainText("time");

  // what is no SBML is refused before the compiler sees it
  await page
    .locator("[data-step='model'] input[type='file']")
    .setInputFiles({ name: "notes.xml", mimeType: "application/xml", buffer: Buffer.from("<a/>") });
  await expect(page.locator("[data-open-error]")).toContainText("no SBML document");
});

test("the events of a model execute in a run of Gillespie", async ({ page }) => {
  const errors = consoleErrors(page);
  await page.goto("/");
  // an event resets the species whenever a firing takes it above 5: no replicate ends higher
  const event = `<listOfEvents><event useValuesFromTriggerTime="true"><trigger initialValue="true" persistent="true"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><gt/><ci>X</ci><cn>5</cn></apply></math></trigger><listOfEventAssignments><eventAssignment variable="X"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>0</cn></math></eventAssignment></listOfEventAssignments></event></listOfEvents>`;
  await openFile(page, "with_event.xml", immigration("with_event", "<ci>k1</ci>", event));
  await expect(page.locator("[data-method='gillespie'] input")).toBeChecked();
  await page.getByLabel("Steps").fill("5");
  await page.locator("[data-run]").click();
  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");
  const sample = page.waitForEvent("download");
  await page.locator("[data-download='sample']").click();
  const csv = await readFile(await (await sample).path(), "utf8");
  const amounts = csv
    .trim()
    .split("\n")
    .slice(1)
    .map((row) => Number(row.split(",")[2]));
  expect(amounts.length).toBeGreaterThan(100);
  expect(Math.max(...amounts)).toBe(5);
  expect(errors).toEqual([]);
});

test("a negative kinetic law is an error unless it fires in reverse", async ({ page }) => {
  await page.goto("/");
  // a reversible reaction as one reaction with the net rate k1 A - k2 B, from 50 B
  const sbml = await readFile(
    join(import.meta.dirname, "../../../crates/sim/tests/models/net_rate.xml"),
    "utf8",
  );
  await openFile(page, "net_rate.xml", sbml);
  const option = page.locator("[data-negative-propensity]");
  await expect(option).toBeVisible();
  await expect(option).toContainText(
    "exact only when the net law is forward minus backward mass action",
  );
  const reverse = page.getByLabel("Fire a negative kinetic law in reverse");
  await expect(reverse).not.toBeChecked();
  // the option belongs to the method of Gillespie
  await page.locator("[data-method='deterministic']").click();
  await expect(option).toBeHidden();
  await page.locator("[data-method='gillespie']").click();
  await page.getByLabel("Steps").fill("5");

  // the default: the run fails with the reaction and its propensity
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-run-error]")).toContainText(
    "the propensity of the reaction J is -5",
  );

  await reverse.check();
  await page.locator("[data-run]").click();
  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");

  // the curator of the page gets the setting of the modeler and reproduces the report
  await page.locator("[data-curate]").click();
  await expect(page.locator("[data-opened]")).toContainText("net_rate.xml");
  const same = page.getByLabel("Fire a negative kinetic law in reverse");
  await expect(same).toBeChecked();
  await expect(page.locator("[data-negative-propensity]")).toContainText(
    "Use the setting of the modeler",
  );
  await page.locator("[data-run]").click();
  const curated = page.locator("[data-verdict]");
  await expect(curated).toBeVisible({ timeout: 240_000 });
  await expect(curated).toHaveAttribute("data-good", "true");
  // without the setting the curator fails as the modeler did
  await same.uncheck();
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-run-error]")).toContainText("the propensity of the reaction J");
});

test("a model of rate equations runs with a system size", async ({ page }) => {
  const errors = consoleErrors(page);
  await page.goto("/");
  // a production of the rate 1 and a loss of the rate 0.1 X, from the amount 0.5
  const sbml = await readFile(
    join(import.meta.dirname, "../../../crates/sim/tests/models/rate_equation.xml"),
    "utf8",
  );
  await openFile(page, "rate_equation.xml", sbml);
  const option = page.locator("[data-system-size]");
  await expect(option).toBeVisible();
  await expect(option).toContainText("The initial amounts must be whole numbers of particles");
  const size = page.getByLabel("System size");
  await expect(size).toHaveValue("");
  // the setting belongs to the method of Gillespie
  await page.locator("[data-method='deterministic']").click();
  await expect(option).toBeHidden();
  await page.locator("[data-method='gillespie']").click();
  await page.getByLabel("Steps").fill("5");

  // as it is written the model has half a particle, which a loss at the amount 0.5 takes below
  // zero: it happens in one of the first replicates
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-run-error]")).toContainText(
    "takes the amount of X from 0.5 to -0.5",
  );

  // what is no positive number is named and does not run
  await size.fill("0");
  await expect(page.locator("[data-problem]")).toContainText(
    "The system size is a positive number, or empty.",
  );
  await expect(page.locator("[data-run]")).toBeDisabled();

  await size.fill("10");
  await page.locator("[data-run]").click();
  const verdict = page.locator("[data-verdict]");
  await expect(verdict).toBeVisible({ timeout: 240_000 });
  await expect(verdict).toHaveAttribute("data-good", "true");
  // the values stay in the units of the model: tenths, from the 0.5 of the start
  const sample = page.waitForEvent("download");
  await page.locator("[data-download='sample']").click();
  const rows = (await readFile(await (await sample).path(), "utf8")).trim().split("\n").slice(1);
  expect(rows[0]).toBe("0,0,0.5");
  const amounts = rows.map((row) => Number(row.split(",")[2]));
  expect(amounts.every((x) => Math.abs(x * 10 - Math.round(x * 10)) < 1e-9)).toBe(true);
  expect(amounts.some((x) => !Number.isInteger(x))).toBe(true);

  // the curator of the page gets the system size of the modeler and reproduces the report
  await page.locator("[data-curate]").click();
  await expect(page.locator("[data-opened]")).toContainText("rate_equation.xml");
  const same = page.getByLabel("System size");
  await expect(same).toHaveValue("10");
  await expect(page.locator("[data-system-size]")).toContainText(
    "Use the system size of the modeler",
  );
  await page.locator("[data-run]").click();
  const curated = page.locator("[data-verdict]");
  await expect(curated).toBeVisible({ timeout: 240_000 });
  await expect(curated).toHaveAttribute("data-good", "true");
  // without it the curator fails as the modeler did
  await same.fill("");
  await page.locator("[data-run]").click();
  await expect(page.locator("[data-run-error]")).toContainText("takes the amount of X");
  expect(errors).toEqual([]);
});

test("the workers of a run are a setting, which changes no result and is kept", async ({
  page,
}) => {
  const errors = consoleErrors(page);
  await page.goto("/?example=immigration_death");
  await expect(page.locator("[data-opened]")).toContainText("immigration_death");
  const cores = await page.evaluate(() => navigator.hardwareConcurrency);

  // every logical core by default, and every number of them to choose from
  const workers = page.getByLabel("Workers");
  await expect(workers).toHaveValue("max");
  await expect(workers.locator("option")).toHaveCount(cores + 1);
  await expect(workers.locator("option").first()).toHaveText(`Maximum (${cores})`);

  const metric = async (name: string) =>
    Number((await page.locator(`[data-metrics] [data-metric='${name}']`).innerText()).trim());
  /** Runs the example and gives its report. */
  const report = async (): Promise<string> => {
    await page.locator("[data-run]").click();
    await expect(page.locator("[data-verdict]")).toBeVisible({ timeout: 240_000 });
    const download = page.waitForEvent("download");
    await page.locator("[data-download='report']").click();
    return readFile(await (await download).path(), "utf8");
  };

  // the simulation and the analysis take the workers, the analysis a time each at least
  const all = await report();
  expect(await metric("workers")).toBe(cores);
  expect(await metric("analysis-workers")).toBe(Math.min(cores, 51));

  await workers.selectOption("1");
  const one = await report();
  expect(await metric("workers")).toBe(1);
  expect(await metric("analysis-workers")).toBe(1);
  // the replicates and the tests do not depend on the workers: the report is the same file
  expect(one).toBe(all);

  // the choice is a setting of the page: the curator has it, and the next visit
  await page.goto("/#/curator");
  await expect(page.getByLabel("Workers")).toHaveValue("1");
  await page.reload();
  await expect(page.getByLabel("Workers")).toHaveValue("1");
  await page.getByLabel("Workers").selectOption("max");
  await page.goto("/?example=immigration_death");
  await expect(page.getByLabel("Workers")).toHaveValue("max");
  expect(errors).toEqual([]);
});
