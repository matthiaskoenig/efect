import { expect, test } from "@playwright/test";

test("the about page links its sources and the documentation", async ({ page }) => {
  await page.goto("/#/about");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  const sources = page.locator("[data-sources] a");
  await expect(sources).toHaveCount(5);
  const links = await sources.evaluateAll((all) => all.map((a) => (a as HTMLAnchorElement).href));
  expect(links).toContain("https://github.com/tjsego/ssr_project_2024");
  expect(links).toContain("https://github.com/tjsego/libSSR");
  expect(links).toContain("https://github.com/matthiaskoenig/sbmlsim-core");
  expect(links).toContain("https://github.com/matthiaskoenig/efect");
  // the documentation is served beside the page, wherever the page is served
  const docs = new URL("docs/", page.url().split("#")[0]).href;
  expect(links).toContain(docs);
  await expect(page.locator("[data-tab='docs']")).toHaveAttribute("href", /docs\/$/u);
  await expect(page.getByTestId("footer-docs")).toHaveAttribute("href", /docs\/$/u);

  // the running text is justified and hyphenated
  const text = page.locator(".running-text").first();
  await expect(text).toHaveCSS("text-align", "justify");
  await expect(text).toHaveCSS("hyphens", "auto");
});
