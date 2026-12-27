<script setup lang="ts">
// How samples are compared: the choice of a modeler, which the report carries to a curator.

import type { TestName } from "../engine/efect";

const test = defineModel<TestName>({ required: true });

const CHOICES: { value: TestName; label: string; text: string }[] = [
  {
    value: "efect",
    label: "EFECT",
    text: "Characteristic function of every variable and time. Its report is the one of libSSR, which other tools read.",
  },
  {
    value: "ks",
    label: "Distribution functions",
    text: "Distribution function of every variable and time, compared by Kolmogorov-Smirnov. A third of the replicates, exact p-values.",
  },
  {
    value: "joint",
    label: "Joint distribution",
    text: "Random projections of whole trajectories. Also sees how times and variables depend on each other.",
  },
];
</script>

<template>
  <fieldset>
    <legend class="text-sm font-medium text-slate-700 dark:text-slate-200">Test</legend>
    <div class="mt-1.5 grid gap-2 sm:grid-cols-3">
      <label
        v-for="choice in CHOICES"
        :key="choice.value"
        :data-test="choice.value"
        class="flex cursor-pointer gap-2.5 rounded-md border px-3 py-2.5 text-sm has-focus-visible:outline-2 has-focus-visible:outline-offset-1 has-focus-visible:outline-brand-500"
        :class="
          test === choice.value
            ? 'border-brand-500 bg-brand-50 dark:border-brand-500 dark:bg-brand-700/15'
            : 'border-slate-300 hover:border-slate-400 dark:border-slate-700 dark:hover:border-slate-600'
        "
      >
        <input
          v-model="test"
          type="radio"
          name="test"
          :value="choice.value"
          class="mt-0.5 size-4 shrink-0 accent-brand-600"
        />
        <span>
          <span class="block font-medium text-slate-800 dark:text-slate-100">
            {{ choice.label }}
          </span>
          <span class="mt-0.5 block text-xs text-slate-500 dark:text-slate-400">
            {{ choice.text }}
          </span>
        </span>
      </label>
    </div>
  </fieldset>
</template>
