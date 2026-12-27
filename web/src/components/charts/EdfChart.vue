<script setup lang="ts">
// Empirical distribution functions over the values: one, or two to compare. A function of
// all distinct values of a sample is drawn as its steps; a compressed one, whose knots are
// quantiles of the sample, as the line through its knots.

import { computed } from "vue";

import type { Edf } from "../../engine/efect";
import { significant } from "../../model/format";
import ChartLegend, { type LegendEntry } from "./ChartLegend.vue";
import { edfAt, edfPoints } from "./edf";
import { linePath, padded } from "./scale";
import XYChart from "./XYChart.vue";

const props = defineProps<{
  /** One function, or two to compare: the second is drawn dashed in a second ink. */
  series: { name: string; edf: Edf }[];
  /** What the values are. */
  xLabel: string;
}>();

const COLORS = ["var(--chart-1)", "var(--chart-2)"];

const curves = computed(() =>
  props.series.map(({ name, edf }, index) => ({
    name,
    edf,
    color: COLORS[index % COLORS.length]!,
    dashed: index > 0,
    ...edfPoints(edf),
  })),
);

const xDomain = computed<[number, number]>(() => {
  const values = props.series.flatMap(({ edf }) => [edf.values[0]!, edf.values.at(-1)!]);
  return padded(Math.min(...values), Math.max(...values), 0.04);
});

/** The crosshair snaps to the knots of all functions. */
const snap = computed(() =>
  [...new Set(props.series.flatMap(({ edf }) => edf.values))].sort((a, b) => a - b),
);

const legend = computed<LegendEntry[]>(() =>
  curves.value.map((curve) => ({
    label: curve.name,
    color: curve.color,
    mark: curve.dashed ? ("dash" as const) : ("line" as const),
  })),
);
</script>

<template>
  <div data-chart="edf">
    <div class="mb-2">
      <ChartLegend :entries="legend" />
    </div>
    <XYChart
      v-if="curves.length > 0"
      :x-domain="xDomain"
      :y-domain="[0, 1]"
      :x-label="xLabel"
      y-label="Share of the replicates"
      label="Empirical distribution function: the share of the replicates up to a value"
      :snap="snap"
    >
      <template #default="{ x, y, clip }">
        <g :clip-path="clip" fill="none" stroke-width="2" stroke-linejoin="round">
          <path
            v-for="curve in curves"
            :key="curve.name"
            :d="linePath(curve.xs, curve.ys, x, y)"
            :stroke="curve.color"
            :stroke-dasharray="curve.dashed ? '5 3' : undefined"
          />
        </g>
      </template>
      <template #tooltip="{ index }">
        <p class="font-medium text-slate-900 dark:text-slate-100">
          {{ xLabel }} &le; {{ significant(snap[index]!, 4) }}
        </p>
        <p v-for="curve in curves" :key="curve.name">
          <template v-if="curves.length > 1">{{ curve.name }}: </template>
          {{ significant(edfAt(curve.edf, snap[index]!), 3) }}
        </p>
        <p v-if="curves.length === 2" class="text-slate-500 dark:text-slate-400">
          difference
          {{
            significant(
              Math.abs(edfAt(curves[0]!.edf, snap[index]!) - edfAt(curves[1]!.edf, snap[index]!)),
              3,
            )
          }}
        </p>
      </template>
    </XYChart>
  </div>
</template>
