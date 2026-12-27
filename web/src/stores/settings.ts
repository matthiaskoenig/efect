import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";

import { type WorkersChoice, isWorkersChoice, mostWorkers, workersOf } from "../engine/plan";
import { type Theme, applyTheme } from "../theme";

/** Where the settings live. */
export const SETTINGS_KEY = "efect.settings";

const THEMES: Theme[] = ["light", "dark", "system"];

/** Whatever was stored, as far as it can be trusted. */
function stored(): { theme?: unknown; workers?: unknown } {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    const parsed: unknown = raw === null ? {} : JSON.parse(raw);
    return typeof parsed === "object" && parsed !== null ? parsed : {};
  } catch {
    // Unparseable, or a browser refusing storage altogether: the defaults are better than a
    // page that will not load.
    return {};
  }
}

export const useSettingsStore = defineStore("settings", () => {
  const saved = stored();
  const theme = ref<Theme>(
    THEMES.includes(saved.theme as Theme) ? (saved.theme as Theme) : "system",
  );

  /** The logical cores of the machine, the most workers of a run. */
  const cores = mostWorkers(navigator.hardwareConcurrency);
  /**
   * The workers of a run. Every logical core by default: a run is the one thing the page
   * computes, and it is as fast as the machine allows. A stored number above the cores, of
   * a machine which had more, is every core as well.
   */
  const workers = ref<WorkersChoice>(
    isWorkersChoice(saved.workers) && (saved.workers === "max" || saved.workers <= cores)
      ? saved.workers
      : "max",
  );
  /** The number of workers the next run takes. */
  const threads = computed(() => workersOf(workers.value, cores));

  watch(theme, (value) => applyTheme(value), { immediate: true });
  watch(
    [theme, workers],
    () => {
      try {
        localStorage.setItem(
          SETTINGS_KEY,
          JSON.stringify({ theme: theme.value, workers: workers.value }),
        );
      } catch {
        // a browser refusing storage keeps the choices for this visit only
      }
    },
    { immediate: true },
  );

  return { theme, workers, cores, threads };
});
