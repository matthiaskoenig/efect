<script setup lang="ts">
// Empirical characteristic functions over the transform variable: the real and the imaginary
// part of each. The ink says which part, the dash says whose ECF it is.

import { computed } from "vue";

import type { Ecf } from "../../engine/efect";
import { significant } from "../../model/format";
import ChartLegend, { type LegendEntry } from "./ChartLegend.vue";
import { linePath } from "./scale";
import XYChart from "./XYChart.vue";

const props = defineProps<{
  /** One ECF, or two to compare: the second is drawn dashed. */
  series: { name: string; ecf: Ecf }[];
}>();

/** The real or the imaginary parts of the interleaved evaluations. */
const part = (values: number[], offset: 0 | 1): number[] =>
  values.filter((_, index) => index % 2 === offset);

const curves = computed(() =>
  props.series.map(({ name, ecf }, index) => {
    const n = ecf.values.length / 2;
    return {
      name,
      dashed: index > 0,
      t: Array.from({ length: n }, (_, k) => (ecf.final_value * k) / Math.max(1, n - 1)),
      real: part(ecf.values, 0),
      imaginary: part(ecf.values, 1),
    };
  }),
);

const xDomain = computed<[number, number]>(() => [
  0,
  Math.max(...props.series.map(({ ecf }) => ecf.final_value)),
]);

const legend = computed<LegendEntry[]>(() => {
  const parts: LegendEntry[] = [
    { label: "real part", color: "var(--chart-1)", mark: "line" },
    { label: "imaginary part", color: "var(--chart-2)", mark: "line" },
  ];
  if (curves.value.length < 2) {
    return parts;
  }
  return [
    ...parts,
    ...curves.value.map((curve) => ({
      label: curve.name,
      color: "var(--chart-ink-2)",
      mark: curve.dashed ? ("dash" as const) : ("line" as const),
    })),
  ];
});
</script>

<template>
  <div data-chart="ecf">
    <ChartLegend :entries="legend" class="mb-2" />
    <XYChart
      v-if="curves.length > 0"
      :x-domain="xDomain"
      :y-domain="[-1.05, 1.05]"
      x-label="Transform variable"
      y-label="ECF"
      label="Real and imaginary part of the empirical characteristic function"
      :snap="curves[0]!.t"
    >
      <template #default="{ x, y, clip }">
        <g :clip-path="clip" fill="none" stroke-width="2" stroke-linejoin="round">
          <template v-for="curve in curves" :key="curve.name">
            <path
              :d="linePath(curve.t, curve.real, x, y)"
              stroke="var(--chart-1)"
              :stroke-dasharray="curve.dashed ? '5 3' : undefined"
            />
            <path
              :d="linePath(curve.t, curve.imaginary, x, y)"
              stroke="var(--chart-2)"
              :stroke-dasharray="curve.dashed ? '5 3' : undefined"
            />
          </template>
        </g>
      </template>
      <template #tooltip="{ index }">
        <p class="font-medium text-slate-900 dark:text-slate-100">
          t = {{ significant(curves[0]!.t[index]!, 3) }}
        </p>
        <p v-for="curve in curves" :key="curve.name">
          <template v-if="curves.length > 1">{{ curve.name }}: </template>
          {{ significant(curve.real[index] ?? NaN, 3) }}
          {{ (curve.imaginary[index] ?? 0) < 0 ? "-" : "+" }}
          {{ significant(Math.abs(curve.imaginary[index] ?? NaN), 3) }}i
        </p>
      </template>
    </XYChart>
  </div>
</template>
