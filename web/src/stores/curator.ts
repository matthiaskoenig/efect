import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";

import {
  type AnyReport,
  type EfectReport,
  type ReportSummary,
  curatorSize,
  reportTest,
} from "../engine/efect";
import {
  isSystemSize,
  type Method,
  type NegativePropensity,
  type SystemSize,
} from "../engine/request";
import { Cancelled } from "../engine/rpc";
import {
  type CuratorResult,
  CuratorRun,
  type CuratorSource,
  type Progress,
  reportedEcf,
  validateReport,
} from "../engine/session";
import { download, downloadName, jsonText } from "../model/download";
import { type Example, loadExampleModel, loadExampleReport } from "../model/examples";
import { defaultMethod } from "../model/model";
import { type Model, openModel, readFile, workers } from "../model/source";
import type { Status } from "./modeler";
import { useSettingsStore } from "./settings";

/** A report the curator holds, with what the module says of it. */
export interface LoadedReport {
  name: string;
  report: AnyReport;
  summary: ReportSummary;
}

/**
 * The seed of a curator unless they say otherwise. It is not the default seed of a modeler:
 * a curator with the same tool and the same seed repeats the replicates of the report, which
 * tests nothing.
 */
export const CURATOR_SEED = 1;

export const useCuratorStore = defineStore("curator", () => {
  const loaded = shallowRef<LoadedReport | null>(null);
  const reportError = ref<string | null>(null);

  /** What the own sample is: replicates of a model, or the sample of another simulator. */
  const kind = ref<"model" | "csv">("model");
  const model = shallowRef<Model | null>(null);
  const csv = shallowRef<{ name: string; text: string } | null>(null);
  const opening = ref(false);
  const sourceError = ref<string | null>(null);
  const method = ref<Method>("gillespie");
  /** The setting of the modeler: a report does not hold it. */
  const negativePropensity = ref<NegativePropensity>("error");
  /** The setting of the modeler too. */
  const systemSize = ref<SystemSize>(null);
  const seed = ref(CURATOR_SEED);

  const status = ref<Status>("idle");
  const progress = shallowRef<Progress | null>(null);
  const result = shallowRef<CuratorResult | null>(null);
  const error = ref<string | null>(null);
  let run: CuratorRun | undefined;

  const problem = computed<string | null>(() => {
    if (loaded.value === null) {
      return "Load a report first.";
    }
    if (kind.value === "csv") {
      return csv.value === null ? "Load the sample of your simulator." : null;
    }
    if (model.value === null) {
      return "Load the model of the report.";
    }
    if (method.value === "gillespie" && !isSystemSize(systemSize.value)) {
      return "The system size is a positive number, or empty.";
    }
    if (!Number.isSafeInteger(seed.value) || seed.value < 0) {
      return "The seed is a whole number, 0 or larger.";
    }
    return null;
  });

  function reset(): void {
    run?.cancel();
    run = undefined;
    status.value = "idle";
    progress.value = null;
    result.value = null;
    error.value = null;
  }

  /** Takes a report after the module checked it. */
  async function setReport(name: string, value: unknown): Promise<void> {
    reset();
    loaded.value = null;
    reportError.value = null;
    try {
      const summary = await validateReport(workers(), value);
      loaded.value = { name, report: value as AnyReport, summary };
    } catch (cause) {
      reportError.value = `${name} is no report: ${cause instanceof Error ? cause.message : String(cause)}`;
    }
  }

  async function openReportText(name: string, text: string): Promise<void> {
    let value: unknown;
    try {
      value = JSON.parse(text);
    } catch {
      reset();
      loaded.value = null;
      reportError.value = `${name} is no JSON.`;
      return;
    }
    await setReport(name, value);
  }

  async function openReportFile(file: File): Promise<void> {
    await openReportText(file.name, await readFile(file));
  }

  async function open(
    load: () => Promise<Model>,
    with_?: Method,
    negative: NegativePropensity = "error",
    size: SystemSize = null,
  ): Promise<void> {
    reset();
    opening.value = true;
    sourceError.value = null;
    model.value = null;
    try {
      const opened = await load();
      model.value = opened;
      method.value = with_ ?? defaultMethod(opened.info);
      negativePropensity.value = negative;
      systemSize.value = size;
      kind.value = "model";
    } catch (cause) {
      sourceError.value = cause instanceof Error ? cause.message : String(cause);
    } finally {
      opening.value = false;
    }
  }

  function openModelFile(file: File): Promise<void> {
    return open(async () => openModel(file.name, "your file", await readFile(file)));
  }

  async function openCsvFile(file: File): Promise<void> {
    reset();
    sourceError.value = null;
    try {
      csv.value = { name: file.name, text: await readFile(file) };
      kind.value = "csv";
    } catch (cause) {
      csv.value = null;
      sourceError.value = cause instanceof Error ? cause.message : String(cause);
    }
  }

  /** The report and the model of an example of the repository. */
  async function openExample(example: Example): Promise<void> {
    try {
      await openReportText(`${example.id}/efect_report.json`, await loadExampleReport(example));
    } catch (cause) {
      reportError.value = cause instanceof Error ? cause.message : String(cause);
    }
    await open(
      async () => openModel(example.id, "example", await loadExampleModel(example)),
      example.method,
      example.negativePropensity,
      example.systemSize,
    );
    seed.value = example.seed + 1;
  }

  /** The report a modeler of this page just produced, with its model. */
  async function adopt(
    name: string,
    report: AnyReport,
    from: Model,
    with_: Method,
    negative: NegativePropensity,
    size: SystemSize,
    modelerSeed: number,
  ): Promise<void> {
    await setReport(downloadName(name, "report", reportTest(report)), report);
    reset();
    model.value = from;
    method.value = with_;
    negativePropensity.value = negative;
    systemSize.value = size;
    kind.value = "model";
    seed.value = modelerSeed + 1;
    sourceError.value = null;
  }

  async function start(): Promise<void> {
    const report = loaded.value?.report;
    if (report === undefined || problem.value !== null || status.value === "running") {
      return;
    }
    const source: CuratorSource =
      kind.value === "csv"
        ? { kind: "csv", csv: csv.value!.text }
        : {
            kind: "model",
            model: model.value!.compiled,
            method: method.value,
            negativePropensity: negativePropensity.value,
            systemSize: systemSize.value,
            seed: seed.value,
          };
    reset();
    const mine = new CuratorRun(workers(), useSettingsStore().threads);
    run = mine;
    status.value = "running";
    try {
      const found = await mine.run(report, source, (now) => {
        if (run === mine) {
          progress.value = now;
        }
      });
      if (run === mine) {
        result.value = found;
        status.value = "done";
      }
    } catch (cause) {
      if (run !== mine || cause instanceof Cancelled) {
        return;
      }
      mine.cancel();
      error.value = cause instanceof Error ? cause.message : String(cause);
      status.value = "failed";
    }
  }

  function cancel(): void {
    reset();
  }

  /** The replicates the test takes: what a curator simulates. */
  const size = computed(() =>
    loaded.value === null
      ? null
      : curatorSize(loaded.value.summary.test, loaded.value.summary.sample_size),
  );

  /** The ECF of the report at the worst cell, to draw under the own one, of the test `efect`. */
  const reported = computed(() => {
    const report = loaded.value?.report;
    const found = result.value;
    return report === undefined || found === null || found.test !== "efect"
      ? null
      : reportedEcf(report as EfectReport, found.worst.time, found.worst.variable);
  });

  function save(): void {
    const found = result.value;
    if (found === null || loaded.value === null) {
      return;
    }
    const name = model.value?.name ?? csv.value?.name ?? loaded.value.name;
    download(
      downloadName(name, "comparison", found.test),
      jsonText(found.comparison),
      "application/json",
    );
  }

  return {
    loaded,
    reportError,
    kind,
    model,
    csv,
    opening,
    sourceError,
    method,
    negativePropensity,
    systemSize,
    seed,
    status,
    progress,
    result,
    error,
    problem,
    size,
    reported,
    openReportFile,
    openModelFile,
    openCsvFile,
    openExample,
    adopt,
    start,
    cancel,
    save,
  };
});
