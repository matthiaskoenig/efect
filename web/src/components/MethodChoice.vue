<script setup lang="ts">
import type { Method } from "../engine/request";

const method = defineModel<Method>({ required: true });

const CHOICES: { value: Method; label: string; text: string }[] = [
  {
    value: "gillespie",
    label: "Gillespie",
    text: "Stochastic simulation: the reactions fire at random times.",
  },
  {
    value: "deterministic",
    label: "Deterministic with distributions",
    text: "Differential equations whose initial values draw from distributions (SBML distrib).",
  },
];
</script>

<template>
  <fieldset>
    <legend class="text-sm font-medium text-slate-700 dark:text-slate-200">Method</legend>
    <div class="mt-1.5 grid gap-2 sm:grid-cols-2">
      <label
        v-for="choice in CHOICES"
        :key="choice.value"
        :data-method="choice.value"
        class="flex cursor-pointer gap-2.5 rounded-md border px-3 py-2.5 text-sm has-focus-visible:outline-2 has-focus-visible:outline-offset-1 has-focus-visible:outline-brand-500"
        :class="
          method === choice.value
            ? 'border-brand-500 bg-brand-50 dark:border-brand-500 dark:bg-brand-700/15'
            : 'border-slate-300 hover:border-slate-400 dark:border-slate-700 dark:hover:border-slate-600'
        "
      >
        <input
          v-model="method"
          type="radio"
          name="method"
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
