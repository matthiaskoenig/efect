<script setup lang="ts">
// Empirical characteristic functions over the transform variable: the real and the imaginary
// part of each. The ink says which part, the dash says whose ECF it is.

import { computed, ref } from "vue";

import type { Ecf } from "../../engine/efect";
import { significant } from "../../model/format";
import ChartLegend, { type LegendEntry } from "./ChartLegend.vue";
import { linePath, signalFraction } from "./scale";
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

const end = computed(() => Math.max(...props.series.map(({ ecf }) => ecf.final_value)));

/**
 * The part of the domain in which the functions are not flat at zero. An ECF is evaluated
 * over several periods of its distribution, and the one of a wide distribution has decayed
 * within a small part of them: the plot opens on that part.
 */
const signal = computed(() =>
  Math.max(...props.series.map(({ ecf }) => signalFraction(ecf.values))),
);
const zoomable = computed(() => signal.value < 0.7);
const full = ref(false);

const xDomain = computed<[number, number]>(() => [
  0,
  zoomable.value && !full.value ? end.value * signal.value : end.value,
]);

/** The crosshair snaps to the evaluations of the domain shown. */
const snap = computed(() => (curves.value[0]?.t ?? []).filter((t) => t <= xDomain.value[1]));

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
    <div class="mb-2 flex flex-wrap items-center justify-between gap-x-4 gap-y-1">
      <ChartLegend :entries="legend" />
      <button
        v-if="zoomable"
        type="button"
        data-ecf-range
        class="text-xs text-brand-700 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500 dark:text-brand-300"
        @click="full = !full"
      >
        {{ full ? "Zoom to the decay" : "Show the whole domain" }}
      </button>
    </div>
    <XYChart
      v-if="curves.length > 0"
      :x-domain="xDomain"
      :y-domain="[-1.05, 1.05]"
      x-label="Transform variable"
      y-label="ECF"
      label="Real and imaginary part of the empirical characteristic function"
      :snap="snap"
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
