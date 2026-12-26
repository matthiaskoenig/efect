<script setup lang="ts">
import { computed } from "vue";

import type { SampleView } from "../engine/session";
import { overTime, replicatesOverTime } from "../model/sample";
import ChartLegend, { type LegendEntry } from "./charts/ChartLegend.vue";
import TrajectoryChart from "./charts/TrajectoryChart.vue";

const props = defineProps<{ view: SampleView; timeUnit: string }>();

const LEGEND: LegendEntry[] = [
  { label: "median", color: "var(--chart-1)", mark: "line" },
  { label: "25-75 %", color: "var(--chart-1)", mark: "band", opacity: 0.46 },
  { label: "5-95 %", color: "var(--chart-1)", mark: "band", opacity: 0.16 },
  { label: "replicates", color: "var(--chart-ink-2)", mark: "line", opacity: 0.6 },
];

const panels = computed(() => {
  const { summary, trajectories, trajectoryCount } = props.view;
  const n = summary.variables.length;
  return summary.variables.map((variable, index) => ({
    variable,
    quantiles: summary.quantiles.map((cells) => overTime(cells, n, index)) as [
      number[],
      number[],
      number[],
      number[],
      number[],
    ],
    trajectories: replicatesOverTime(trajectories, trajectoryCount, n, index),
  }));
});

const timeLabel = computed(() => (props.timeUnit === "" ? "Time" : `Time (${props.timeUnit})`));
</script>

<template>
  <div>
    <ChartLegend :entries="LEGEND" class="mb-3" />
    <div class="grid gap-x-6 gap-y-5" :class="panels.length > 1 ? 'md:grid-cols-2' : ''">
      <TrajectoryChart
        v-for="panel in panels"
        :key="panel.variable"
        :variable="panel.variable"
        :times="view.summary.times"
        :quantiles="panel.quantiles"
        :trajectories="panel.trajectories"
        :time-label="timeLabel"
      />
    </div>
  </div>
</template>
