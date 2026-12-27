import { defineStore } from "pinia";
import { computed, reactive, ref, shallowRef } from "vue";

import type { Ecf, EfectReport, Schedule, TestName } from "../engine/efect";
import {
  type Method,
  type NegativePropensity,
  type Setup,
  type SystemSize,
  setupProblem,
  uniformTimes,
} from "../engine/request";
import { Cancelled } from "../engine/rpc";
import {
  ModelerRun,
  type ModelerResult,
  type Progress,
  type RunOptions,
  reportedEcf,
} from "../engine/session";
import { type DownloadKind, download, downloadName, jsonText } from "../model/download";
import { type Example, loadExampleModel, loadExamples } from "../model/examples";
import { defaultMethod, defaultVariables } from "../model/model";
import { type Model, openModel, readFile, workers } from "../model/source";
import { useSettingsStore } from "./settings";

/** What a modeler sets: the simulation and, further down, the test. */
export interface ModelerForm {
  method: Method;
  negativePropensity: NegativePropensity;
  systemSize: SystemSize;
  variables: string[];
  end: number;
  steps: number;
  seed: number;
  /** How samples are compared. */
  test: TestName;
  sigFigs: number;
  // the test `efect`
  threshold: number;
  deviations: number;
  schedule: Schedule;
  pilotSize: number;
  initialSize: number;
  maxSize: number;
  ecfCount: number;
  ecfPeriods: number;
  // the tests `ks` and `joint`
  tolerance: number;
  alpha: number;
  knots: number;
  // the test `joint`
  directions: number;
  calibration: number;
}

/** The defaults of the test, the ones of the publication. */
export const DEFAULT_FORM: ModelerForm = {
  method: "gillespie",
  negativePropensity: "error",
  systemSize: null,
  variables: [],
  end: 10,
  steps: 50,
  seed: 0,
  test: "efect",
  sigFigs: 6,
  threshold: 0.075,
  deviations: 3,
  schedule: "pilot",
  pilotSize: 1000,
  initialSize: 100,
  maxSize: 100000,
  ecfCount: 100,
  ecfPeriods: 5,
  tolerance: 0.05,
  alpha: 0.05,
  knots: 200,
  directions: 64,
  calibration: 1000,
};

const whole = (value: number, least: number) => Number.isSafeInteger(value) && value >= least;
const positive = (value: number) => Number.isFinite(value) && value > 0;

/** The reason a form cannot be run, or `null`. */
export function formProblem(form: ModelerForm): string | null {
  if (!positive(form.end)) {
    return "The simulation end is a positive number.";
  }
  if (!whole(form.steps, 1) || form.steps > 10000) {
    return "The number of steps is a whole number from 1 to 10000.";
  }
  if (!whole(form.sigFigs, 1) || form.sigFigs > 17) {
    return "The significant figures are a whole number from 1 to 17.";
  }
  const problem = form.test === "efect" ? efectProblem(form) : distributionProblem(form);
  if (problem !== null) {
    return problem;
  }
  return setupProblem(formSetup(form));
}

/** The reason the options of the test `efect` cannot be run, or `null`. */
function efectProblem(form: ModelerForm): string | null {
  if (!positive(form.threshold)) {
    return "The threshold is a positive number.";
  }
  if (!Number.isFinite(form.deviations) || form.deviations < 0) {
    return "The standard deviations are 0 or more.";
  }
  const first = form.schedule === "pilot" ? form.pilotSize : form.initialSize;
  if (!whole(first, 4) || first % 2 !== 0) {
    return form.schedule === "pilot"
      ? "The pilot size is an even number, 4 or larger."
      : "The initial size is an even number, 4 or larger.";
  }
  if (!whole(form.maxSize, first)) {
    return form.schedule === "pilot"
      ? "The largest size is a whole number, the pilot size or larger."
      : "The largest size is a whole number, the initial size or larger.";
  }
  if (!whole(form.ecfCount, 2) || form.ecfCount > 10000) {
    return "The ECF evaluations are a whole number from 2 to 10000.";
  }
  if (!positive(form.ecfPeriods)) {
    return "The ECF periods are a positive number.";
  }
  return null;
}

/** The reason the options of the tests `ks` and `joint` cannot be run, or `null`. */
function distributionProblem(form: ModelerForm): string | null {
  const probability = (value: number) => Number.isFinite(value) && value > 0 && value < 1;
  if (!probability(form.tolerance) || form.tolerance < 0.005) {
    return "The tolerance is a number from 0.005 to below 1.";
  }
  if (!probability(form.alpha)) {
    return "The level is a number above 0 and below 1.";
  }
  if (!whole(form.knots, 0) || form.knots === 1 || form.knots > 100000) {
    return "The knots are a whole number from 2 to 100000, or 0 for every value.";
  }
  if (form.test === "joint") {
    if (!whole(form.directions, 1) || form.directions > 4096) {
      return "The directions are a whole number from 1 to 4096.";
    }
    if (!whole(form.calibration, 2) || form.calibration > 100000) {
      return "The calibration replicates are a whole number from 2 to 100000.";
    }
  }
  return null;
}

export function formSetup(form: ModelerForm): Setup {
  return {
    method: form.method,
    negativePropensity: form.negativePropensity,
    systemSize: form.systemSize,
    variables: [...form.variables],
    times:
      Number.isInteger(form.steps) && form.steps >= 1 && form.end > 0
        ? uniformTimes(form.end, form.steps)
        : [],
    seed: form.seed,
  };
}

export function formOptions(form: ModelerForm): RunOptions {
  return {
    test: form.test,
    modeler: {
      sampling: { ecf: { count: form.ecfCount, periods: form.ecfPeriods } },
      threshold: form.threshold,
      deviations: form.deviations,
      schedule: form.schedule,
      pilot_size: form.pilotSize,
      initial_size: form.initialSize,
      max_size: form.maxSize,
      sig_figs: form.sigFigs,
    },
    distribution: {
      tolerance: form.tolerance,
      alpha: form.alpha,
      knots: form.knots,
      sig_figs: form.sigFigs,
      directions: form.directions,
      calibration: form.calibration,
    },
  };
}

export type Status = "idle" | "running" | "done" | "failed";

export const useModelerStore = defineStore("modeler", () => {
  const examples = ref<Example[]>([]);
  const examplesError = ref<string | null>(null);

  const model = shallowRef<Model | null>(null);
  const opening = ref(false);
  const openError = ref<string | null>(null);

  const form = reactive<ModelerForm>({ ...DEFAULT_FORM });
  const problem = computed(() => (model.value === null ? null : formProblem(form)));

  const status = ref<Status>("idle");
  const progress = shallowRef<Progress | null>(null);
  const result = shallowRef<ModelerResult | null>(null);
  const error = ref<string | null>(null);
  /** The options of the ECFs of the result, for the ECF of a cell. */
  let ecfOptions = { count: DEFAULT_FORM.ecfCount, periods: DEFAULT_FORM.ecfPeriods };
  let run: ModelerRun | undefined;

  async function fetchExamples(): Promise<void> {
    try {
      examples.value = await loadExamples();
      examplesError.value = null;
    } catch (cause) {
      examplesError.value = cause instanceof Error ? cause.message : String(cause);
    }
  }

  function reset(): void {
    run?.cancel();
    run = undefined;
    status.value = "idle";
    progress.value = null;
    result.value = null;
    error.value = null;
  }

  /** Opens a model and fills the form: with the setup of an example, or with defaults. */
  async function open(load: () => Promise<Model>, example?: Example): Promise<void> {
    reset();
    opening.value = true;
    openError.value = null;
    model.value = null;
    try {
      const opened = await load();
      model.value = opened;
      Object.assign(form, DEFAULT_FORM, {
        method: example?.method ?? defaultMethod(opened.info),
        negativePropensity: example?.negativePropensity ?? DEFAULT_FORM.negativePropensity,
        systemSize: example?.systemSize ?? DEFAULT_FORM.systemSize,
        variables: example?.variables ?? defaultVariables(opened.info),
        end: example?.end ?? DEFAULT_FORM.end,
        steps: example?.steps ?? DEFAULT_FORM.steps,
        seed: example?.seed ?? DEFAULT_FORM.seed,
      });
    } catch (cause) {
      openError.value = cause instanceof Error ? cause.message : String(cause);
    } finally {
      opening.value = false;
    }
  }

  function openFile(file: File): Promise<void> {
    return open(async () => openModel(file.name, "your file", await readFile(file)));
  }

  async function openExample(id: string): Promise<void> {
    if (examples.value.length === 0) {
      await fetchExamples();
    }
    const example = examples.value.find((entry) => entry.id === id);
    if (example === undefined) {
      model.value = null;
      openError.value = examplesError.value ?? `There is no example ${id}.`;
      return;
    }
    await open(
      async () => openModel(example.id, "example", await loadExampleModel(example)),
      example,
    );
  }

  async function start(): Promise<void> {
    const opened = model.value;
    if (opened === null || problem.value !== null || status.value === "running") {
      return;
    }
    reset();
    const mine = new ModelerRun(workers(), useSettingsStore().threads);
    run = mine;
    status.value = "running";
    ecfOptions = { count: form.ecfCount, periods: form.ecfPeriods };
    try {
      const found = await mine.run(opened.compiled, formSetup(form), formOptions(form), (now) => {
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

  /** Stops the run and goes back to the setup. */
  function cancel(): void {
    reset();
  }

  /**
   * The ECF of a cell of the result: the one of the report when the sample was accepted,
   * otherwise the one of the whole sample.
   */
  async function ecf(time: number, variable: number): Promise<Ecf> {
    if (run === undefined || result.value === null) {
      throw new Error("There is no sample.");
    }
    const { report, test } = result.value;
    return report === null || test !== "efect"
      ? run.ecf(time, variable, ecfOptions)
      : reportedEcf(report as EfectReport, time, variable);
  }

  async function save(kind: Exclude<DownloadKind, "comparison">): Promise<void> {
    const found = result.value;
    const name = model.value?.name;
    if (found === null || name === undefined || run === undefined) {
      return;
    }
    if (kind === "report" && found.report !== null) {
      download(downloadName(name, kind, found.test), jsonText(found.report), "application/json");
    } else if (kind === "tests") {
      download(downloadName(name, kind), jsonText(found.tests), "application/json");
    } else if (kind === "sample") {
      download(downloadName(name, kind), await run.csv(), "text/csv");
    }
  }

  return {
    examples,
    examplesError,
    model,
    opening,
    openError,
    form,
    problem,
    status,
    progress,
    result,
    error,
    fetchExamples,
    openFile,
    openExample,
    start,
    cancel,
    ecf,
    save,
  };
});
