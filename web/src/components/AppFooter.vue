<script setup lang="ts">
import { computed } from "vue";

import {
  APP_COMMIT,
  APP_VERSION,
  COMMIT_URL,
  DOCS_URL,
  LAB_URL,
  PAPER_URL,
  REPOSITORY_URL,
  SBMLSIM_CORE_URL,
  SBMLSIM_CORE_VERSION,
} from "../build";

/** The commit in the short form git itself prints. */
const shortCommit = computed(() => APP_COMMIT.slice(0, 7));
</script>

<template>
  <footer class="mt-auto border-t border-slate-200 dark:border-slate-800">
    <div class="mx-auto max-w-5xl px-6 py-5 text-xs text-slate-500 dark:text-slate-400">
      <p>
        efect <span data-testid="footer-version">{{ APP_VERSION }}</span><template
          v-if="APP_COMMIT !== ''"
        >
          (<a
            :href="COMMIT_URL(APP_COMMIT)"
            data-testid="footer-commit"
            class="text-brand-700 hover:underline dark:text-brand-300"
            >{{ shortCommit }}</a
          >)</template
        >
        with
        <a :href="SBMLSIM_CORE_URL" class="text-brand-700 hover:underline dark:text-brand-300"
          >sbmlsim-core</a
        >
        {{ SBMLSIM_CORE_VERSION }} is developed on
        <a :href="REPOSITORY_URL" class="text-brand-700 hover:underline dark:text-brand-300"
          >GitHub</a
        >
        (MIT), with its
        <a
          :href="DOCS_URL"
          data-testid="footer-docs"
          class="text-brand-700 hover:underline dark:text-brand-300"
          >documentation</a
        >, in the
        <a :href="LAB_URL" class="text-brand-700 hover:underline dark:text-brand-300"
          >lab of Matthias König</a
        >. If you use it in your work, cite
        <a :href="PAPER_URL" class="text-brand-700 hover:underline dark:text-brand-300"
          >Sego et al. 2026</a
        >.
      </p>
      <p class="mt-1">
        &copy; 2026 Matthias König &middot; Nothing you open here leaves your browser.
      </p>
    </div>
  </footer>
</template>
