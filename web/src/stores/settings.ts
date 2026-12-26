import { defineStore } from "pinia";
import { ref, watch } from "vue";

import { type Theme, applyTheme } from "../theme";

/** Where the settings live. */
export const SETTINGS_KEY = "efect.settings";

const THEMES: Theme[] = ["light", "dark", "system"];

/** Whatever was stored, as far as it can be trusted. */
function stored(): { theme?: unknown } {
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

  watch(
    theme,
    (value) => {
      applyTheme(value);
      try {
        localStorage.setItem(SETTINGS_KEY, JSON.stringify({ theme: value }));
      } catch {
        // a browser refusing storage keeps the choice for this visit only
      }
    },
    { immediate: true },
  );

  return { theme };
});
