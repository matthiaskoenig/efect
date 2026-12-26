<script setup lang="ts">
// The ECF of one cell of the sample: a variable at a time, which the reader chooses.

import { ref, useId, watch } from "vue";

import type { Ecf } from "../engine/efect";
import { significant } from "../model/format";
import EcfChart from "./charts/EcfChart.vue";

const props = defineProps<{
  variables: string[];
  times: number[];
  /** The ECF of the cell of the indices of a time and a variable. */
  load: (time: number, variable: number) => Promise<Ecf>;
}>();

const variable = ref(0);
// The start is a point of one value for most models, whose ECF says little: the end is the
// time to open at.
const time = ref(props.times.length - 1);
const ecf = ref<Ecf | null>(null);
const failure = ref<string | null>(null);
const id = useId();

watch(
  [variable, time],
  async ([v, t]) => {
    try {
      const found = await props.load(t, v);
      // an answer of a choice which is not the current one any more is dropped
      if (variable.value === v && time.value === t) {
        ecf.value = found;
        failure.value = null;
      }
    } catch (cause) {
      failure.value = cause instanceof Error ? cause.message : String(cause);
    }
  },
  { immediate: true },
);
</script>

<template>
  <div>
    <div class="mb-4 flex flex-wrap items-end gap-x-6 gap-y-3">
      <div class="min-w-0">
        <label
          :for="`${id}-variable`"
          class="block text-xs font-medium text-slate-600 dark:text-slate-300"
        >
          Variable
        </label>
        <select
          :id="`${id}-variable`"
          v-model.number="variable"
          data-ecf-variable
          class="mt-1 block max-w-full rounded-md border border-slate-300 bg-white py-1.5 pr-8 pl-2.5 font-mono text-sm focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900"
        >
          <option v-for="(name, index) in variables" :key="name" :value="index">{{ name }}</option>
        </select>
      </div>
      <div class="min-w-48 flex-1 sm:max-w-sm">
        <label
          :for="`${id}-time`"
          class="flex justify-between text-xs font-medium text-slate-600 dark:text-slate-300"
        >
          Time
          <span class="tabular-nums">{{ significant(times[time] ?? 0, 4) }}</span>
        </label>
        <input
          :id="`${id}-time`"
          v-model.number="time"
          data-ecf-time
          type="range"
          min="0"
          :max="times.length - 1"
          step="1"
          class="mt-2.5 block w-full accent-brand-600"
        />
      </div>
    </div>
    <p v-if="failure !== null" role="alert" class="text-sm text-amber-700 dark:text-amber-300">
      {{ failure }}
    </p>
    <EcfChart v-else-if="ecf !== null" :series="[{ name: 'sample', ecf }]" />
  </div>
</template>
