<script setup lang="ts">
// The distribution of one variable over time: the median, the bands of the quantiles and a
// few replicates, so a reader sees both what a replicate does and what the sample does.

import { computed } from "vue";

import { significant } from "../../model/format";
import { bandPath, linePath, padded } from "./scale";
import XYChart from "./XYChart.vue";

const props = defineProps<{
  variable: string;
  times: number[];
  /** The quantiles 5, 25, 50, 75 and 95 % over the times. */
  quantiles: [number[], number[], number[], number[], number[]];
  /** A few replicates, each over the times. */
  trajectories: number[][];
  timeLabel: string;
}>();

const yDomain = computed<[number, number]>(() => {
  const all = [...props.quantiles[0], ...props.quantiles[4], ...props.trajectories.flat()];
  return padded(Math.min(...all), Math.max(...all));
});
const xDomain = computed<[number, number]>(() => [props.times[0]!, props.times.at(-1)!]);
</script>

<template>
  <figure :data-trajectory="variable" class="min-w-0">
    <figcaption
      class="mb-1 truncate font-mono text-xs font-medium text-slate-700 dark:text-slate-200"
      :title="variable"
    >
      {{ variable }}
    </figcaption>
    <XYChart
      :x-domain="xDomain"
      :y-domain="yDomain"
      :x-label="timeLabel"
      y-label="Value"
      :label="`Median and quantiles of ${variable} over time`"
      :height="230"
      :snap="times"
    >
      <template #default="{ x, y, hover, clip }">
        <g :clip-path="clip">
          <path
            :d="bandPath(times, quantiles[0], quantiles[4], x, y)"
            fill="var(--chart-1)"
            opacity="0.16"
          />
          <path
            :d="bandPath(times, quantiles[1], quantiles[3], x, y)"
            fill="var(--chart-1)"
            opacity="0.3"
          />
          <path
            v-for="(trajectory, index) in trajectories"
            :key="index"
            :d="linePath(times, trajectory, x, y)"
            fill="none"
            stroke="var(--chart-ink-2)"
            stroke-width="1"
            opacity="0.45"
          />
          <path
            :d="linePath(times, quantiles[2], x, y)"
            fill="none"
            stroke="var(--chart-1)"
            stroke-width="2"
            stroke-linejoin="round"
          />
        </g>
        <circle
          v-if="hover !== null"
          :cx="x(times[hover]!)"
          :cy="y(quantiles[2][hover]!)"
          r="4.5"
          fill="var(--chart-1)"
          stroke="var(--chart-surface)"
          stroke-width="2"
        />
      </template>
      <template #tooltip="{ index }">
        <p class="font-medium text-slate-900 dark:text-slate-100">
          time {{ significant(times[index]!, 4) }}
        </p>
        <p>median {{ significant(quantiles[2][index]!, 4) }}</p>
        <p>
          25-75 % {{ significant(quantiles[1][index]!, 4) }} to
          {{ significant(quantiles[3][index]!, 4) }}
        </p>
        <p>
          5-95 % {{ significant(quantiles[0][index]!, 4) }} to
          {{ significant(quantiles[4][index]!, 4) }}
        </p>
      </template>
    </XYChart>
  </figure>
</template>
