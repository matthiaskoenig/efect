<script setup lang="ts">
// A distribution function of a report of the tests `ks` and `joint`, which the reader
// chooses: of a variable at a time, or of the projection on a direction.

import { computed, ref, useId } from "vue";

import type { JointReport, KsReport } from "../engine/efect";
import { significant } from "../model/format";
import EdfChart from "./charts/EdfChart.vue";

const props = defineProps<{ report: KsReport | JointReport }>();

const variable = ref(0);
// The start is a point of one value for most models: the end is the time to open at.
const time = ref(props.report.simulationTimes.length - 1);
const direction = ref(0);
const id = useId();

const shown = computed(() => {
  const { report } = props;
  if (report.test === "ks") {
    const edf = report.distributions[time.value * report.variableNames.length + variable.value];
    return edf === undefined ? null : { edf, axis: report.variableNames[variable.value]! };
  }
  const edf = report.projections[direction.value];
  return edf === undefined ? null : { edf, axis: "Projection" };
});

const SELECT =
  "mt-1 block max-w-full rounded-md border border-slate-300 bg-white py-1.5 pr-8 pl-2.5 font-mono text-sm focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900";
const LABEL = "text-xs font-medium text-slate-600 dark:text-slate-300";
</script>

<template>
  <div data-edf-panel>
    <div class="mb-4 flex flex-wrap items-end gap-x-6 gap-y-3">
      <template v-if="report.test === 'ks'">
        <div class="min-w-0">
          <label :for="`${id}-variable`" class="block" :class="LABEL">Variable</label>
          <select
            :id="`${id}-variable`"
            v-model.number="variable"
            data-edf-variable
            :class="SELECT"
          >
            <option v-for="(name, index) in report.variableNames" :key="name" :value="index">
              {{ name }}
            </option>
          </select>
        </div>
        <div class="min-w-48 flex-1 sm:max-w-sm">
          <label :for="`${id}-time`" class="flex justify-between" :class="LABEL">
            Time
            <span class="tabular-nums">
              {{ significant(report.simulationTimes[time] ?? 0, 4) }}
            </span>
          </label>
          <input
            :id="`${id}-time`"
            v-model.number="time"
            data-edf-time
            type="range"
            min="0"
            :max="report.simulationTimes.length - 1"
            step="1"
            class="mt-2.5 block w-full accent-brand-600"
          />
        </div>
      </template>
      <div v-else-if="report.projections.length > 0" class="min-w-48 flex-1 sm:max-w-sm">
        <label :for="`${id}-direction`" class="flex justify-between" :class="LABEL">
          Direction
          <span class="tabular-nums">{{ direction + 1 }} of {{ report.projections.length }}</span>
        </label>
        <input
          :id="`${id}-direction`"
          v-model.number="direction"
          data-edf-direction
          type="range"
          min="0"
          :max="report.projections.length - 1"
          step="1"
          class="mt-2.5 block w-full accent-brand-600"
        />
      </div>
    </div>
    <EdfChart
      v-if="shown !== null"
      :series="[{ name: 'report', edf: shown.edf }]"
      :x-label="shown.axis"
    />
    <p v-else class="text-sm text-slate-500 dark:text-slate-400">
      Every variable is constant in the calibration replicates: the report holds no projection.
    </p>
  </div>
</template>
