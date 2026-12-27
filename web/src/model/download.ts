// The files the page hands out. Nothing is uploaded: a download is a link to a blob.

/** A name of a model as a part of a file name: what is no letter, digit, dot or dash goes. */
export function fileStem(name: string): string {
  const stem = name
    .replace(/\.(xml|sbml|json|csv)$/iu, "")
    .replace(/[^A-Za-z0-9._-]+/gu, "_")
    .replace(/^[._]+|_+$/gu, "");
  return stem === "" ? "model" : stem;
}

/** What a run hands out: the report, the tests of the sizes and the sample. */
export type DownloadKind = "report" | "tests" | "sample" | "comparison";

const SUFFIX: Record<DownloadKind, string> = {
  report: "efect_report.json",
  tests: "efect_tests.json",
  sample: "sample.csv",
  comparison: "efect_comparison.json",
};

/** The tests whose reports are no EFECT reports, which their files name. */
type Test = "efect" | "ks" | "joint";

/**
 * The name of a download of a model, e.g. `immigration_death.efect_report.json`, or
 * `immigration_death.ks_report.json` for the report of the test `ks`.
 */
export function downloadName(model: string, kind: DownloadKind, test: Test = "efect"): string {
  const suffix = SUFFIX[kind];
  return `${fileStem(model)}.${test === "efect" ? suffix : suffix.replace(/^efect_/u, `${test}_`)}`;
}
/** The text of a JSON download: indented, with a final newline. */
export function jsonText(value: unknown): string {
  return `${JSON.stringify(value, undefined, 2)}\n`;
}

/** Hands a text to the browser as a file. */
export function download(name: string, text: string, type: string): void {
  const url = URL.createObjectURL(new Blob([text], { type }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  // the browser has taken the blob by the next task
  setTimeout(() => URL.revokeObjectURL(url), 0);
}
