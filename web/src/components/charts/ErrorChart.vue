<script setup lang="ts">
// The EFECT error over the sample size, on logarithmic axes: the mean of every tested size
// with its standard deviations, the threshold a sample is accepted below and the power law
// of the tests, which predicts the next size.

import { computed } from "vue";

import type { PowerLaw, SizeTest } from "../../engine/efect";
import { count, significant } from "../../model/format";
import ChartLegend, { type LegendEntry } from "./ChartLegend.vue";
import XYChart from "./XYChart.vue";

const props = defineProps<{
  tests: SizeTest[];
  powerLaw: PowerLaw | null;
  threshold: number;
  deviations: number;
}>();

const sizes = computed(() => props.tests.map((test) => test.size));

/** The lower end of a whisker; a logarithmic axis has no place for zero or less. */
const lower = (test: SizeTest): number =>
  Math.max(test.mean - props.deviations * test.stdev, test.mean / 20);
const upper = (test: SizeTest): number => test.mean + props.deviations * test.stdev;

const xDomain = computed<[number, number]>(() => {
  const least = Math.min(...sizes.value);
  const most = Math.max(...sizes.value);
  return [least / 1.6, most * 1.6];
});

const yDomain = computed<[number, number]>(() => {
  const least = Math.min(props.threshold, ...props.tests.map(lower));
  const most = Math.max(props.threshold, ...props.tests.map(upper));
  return [least / 1.5, most * 1.5];
});

/** The ends of the line of the power law, which is straight on these axes. */
const fit = computed(() => {
  const law = props.powerLaw;
  return law === null ? null : xDomain.value.map((n) => ({ n, value: law.a * n ** law.b }));
});

const legend = computed<LegendEntry[]>(() => [
  { label: `mean \u00b1 ${props.deviations} sd`, color: "var(--chart-1)", mark: "dot" },
  ...(props.powerLaw === null
    ? []
    : [
        {
          // the law of the schedule `pilot` has its exponent, the one of `doubling` is fitted
          label:
            props.powerLaw.b === -0.5
              ? `1/\u221an through mean + ${props.deviations} sd`
              : `fit of mean + ${props.deviations} sd`,
          color: "var(--chart-2)",
          mark: "line" as const,
        },
      ]),
  { label: `threshold ${props.threshold}`, color: "var(--chart-ink-2)", mark: "dash" },
]);
</script>

<template>
  <div data-chart="error">
    <ChartLegend :entries="legend" class="mb-2" />
    <XYChart
      v-if="tests.length > 0"
      :x-domain="xDomain"
      :y-domain="yDomain"
      x-log
      y-log
      x-label="Sample size (replicates)"
      y-label="EFECT error"
      label="EFECT error of every tested sample size"
      :snap="sizes"
    >
      <template #default="{ x, y, inner, hover, clip }">
        <line
          :x1="inner.left"
          :x2="inner.right"
          :y1="y(threshold)"
          :y2="y(threshold)"
          stroke="var(--chart-ink-2)"
          stroke-width="1.5"
          stroke-dasharray="5 3"
        />
        <line
          v-if="fit !== null"
          :clip-path="clip"
          :x1="x(fit[0]!.n)"
          :y1="y(fit[0]!.value)"
          :x2="x(fit[1]!.n)"
          :y2="y(fit[1]!.value)"
          stroke="var(--chart-2)"
          stroke-width="2"
        />
        <g v-for="(test, index) in tests" :key="test.size" :data-size="test.size">
          <line
            :x1="x(test.size)"
            :x2="x(test.size)"
            :y1="y(lower(test))"
            :y2="y(upper(test))"
            stroke="var(--chart-1)"
            stroke-width="2"
            stroke-linecap="round"
          />
          <line
            v-for="end in [lower(test), upper(test)]"
            :key="end"
            :x1="x(test.size) - 4"
            :x2="x(test.size) + 4"
            :y1="y(end)"
            :y2="y(end)"
            stroke="var(--chart-1)"
            stroke-width="2"
            stroke-linecap="round"
          />
          <circle
            :cx="x(test.size)"
            :cy="y(test.mean)"
            :r="hover === index ? 6 : 4.5"
            fill="var(--chart-1)"
            stroke="var(--chart-surface)"
            stroke-width="2"
          />
        </g>
      </template>
      <template #tooltip="{ index }">
        <template v-if="tests[index] !== undefined">
          <p class="font-medium text-slate-900 dark:text-slate-100">
            {{ count(tests[index].size) }} replicates
          </p>
          <p>
            error {{ significant(tests[index].mean) }} &plusmn;
            {{ significant(tests[index].stdev, 2) }}
          </p>
          <p>
            mean + {{ deviations }} sd {{ significant(tests[index].statistic) }}
            {{ tests[index].accepted ? "(accepted)" : "" }}
          </p>
        </template>
      </template>
    </XYChart>
  </div>
</template>
