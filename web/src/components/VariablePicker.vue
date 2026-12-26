<script setup lang="ts">
// The variables of the sample: checkable chips of the states of the model. A model with many
// states gets a filter, and the list scrolls within its own height.

import { computed, ref } from "vue";

import type { ModelVariable } from "../model/model";

const props = defineProps<{ variables: ModelVariable[] }>();
const chosen = defineModel<string[]>({ required: true });

const filter = ref("");
const shown = computed(() => {
  const text = filter.value.trim().toLowerCase();
  return text === ""
    ? props.variables
    : props.variables.filter((variable) => variable.id.toLowerCase().includes(text));
});

/** The chosen variables keep the order of the model, which is the order of the report. */
function toggle(id: string): void {
  const next = new Set(chosen.value);
  if (!next.delete(id)) {
    next.add(id);
  }
  const known = props.variables.map((variable) => variable.id).filter((known) => next.has(known));
  const foreign = chosen.value.filter(
    (other) => next.has(other) && !props.variables.some((variable) => variable.id === other),
  );
  chosen.value = [...known, ...foreign];
}
</script>

<template>
  <fieldset class="min-w-0">
    <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
      <legend class="text-sm font-medium text-slate-700 dark:text-slate-200">
        Variables
        <span class="font-normal text-slate-500 dark:text-slate-400">
          &middot; {{ chosen.length }} of {{ variables.length }}
        </span>
      </legend>
      <div class="flex items-center gap-3 text-xs">
        <button
          type="button"
          class="text-brand-700 hover:underline dark:text-brand-300"
          @click="chosen = variables.map((variable) => variable.id)"
        >
          All
        </button>
        <button
          type="button"
          class="text-brand-700 hover:underline dark:text-brand-300"
          @click="chosen = []"
        >
          None
        </button>
      </div>
    </div>
    <input
      v-if="variables.length > 12"
      v-model="filter"
      type="search"
      placeholder="Filter the variables"
      aria-label="Filter the variables"
      class="mt-1.5 block w-full rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-sm focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-brand-500/40 sm:w-64 dark:border-slate-700 dark:bg-slate-900"
    />
    <div class="mt-1.5 flex max-h-40 flex-wrap gap-1.5 overflow-y-auto py-0.5">
      <label
        v-for="variable in shown"
        :key="variable.id"
        :data-variable="variable.id"
        :title="variable.id"
        class="flex max-w-full cursor-pointer items-center gap-1.5 rounded-md border px-2 py-1 font-mono text-xs has-focus-visible:outline-2 has-focus-visible:outline-offset-1 has-focus-visible:outline-brand-500"
        :class="
          chosen.includes(variable.id)
            ? 'border-brand-500 bg-brand-50 text-brand-800 dark:bg-brand-700/20 dark:text-brand-100'
            : 'border-slate-300 text-slate-600 hover:border-slate-400 dark:border-slate-700 dark:text-slate-300'
        "
      >
        <input
          type="checkbox"
          class="size-3.5 shrink-0 accent-brand-600"
          :checked="chosen.includes(variable.id)"
          @change="toggle(variable.id)"
        />
        <span class="truncate">{{ variable.id }}</span>
      </label>
      <p v-if="shown.length === 0" class="text-xs text-slate-500 dark:text-slate-400">
        No variable matches.
      </p>
    </div>
  </fieldset>
</template>
