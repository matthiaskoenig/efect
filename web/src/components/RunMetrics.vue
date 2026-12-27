<script setup lang="ts">
// The throughput of a run: what it simulated, at which rate, and where its time went. The
// numbers are counted and measured by the run (`engine/metrics.ts`).

import { computed } from "vue";

import {
  type Metrics,
  firingsPerSecond,
  replicatesPerSecond,
  totalSeconds,
} from "../engine/metrics";
import { count, duration, quantity } from "../model/format";

const props = defineProps<{ metrics: Metrics }>();

interface Fact {
  key: string;
  label: string;
  value: string;
  /** What the number is, for a reader who points at it. */
  title?: string;
}

const facts = computed<Fact[]>(() => {
  const { metrics } = props;
  const simulated = metrics.workers > 0;
  const list: Fact[] = [
    {
      key: "replicates",
      label: simulated ? "Replicates simulated" : "Replicates read",
      value: count(metrics.replicates),
    },
  ];
  const rate = replicatesPerSecond(metrics);
  if (rate !== null) {
    list.push({
      key: "rate",
      label: "Replicates per second",
      value: quantity(rate),
      title: "The replicates simulated per second of simulation",
    });
  }
  list.push({
    key: "values",
    label: "Values",
    value: quantity(metrics.values),
    title: `${count(metrics.values)}: one per replicate, time and variable`,
  });
  if (metrics.firings !== null) {
    list.push({
      key: "firings",
      label: "Reaction firings",
      value: quantity(metrics.firings),
      title: `${count(metrics.firings)} firings of reactions in the replicates`,
    });
    const firings = firingsPerSecond(metrics);
    if (firings !== null) {
      list.push({
        key: "firing-rate",
        label: "Firings per second",
        value: quantity(firings),
        title: "The firings of reactions per second of simulation",
      });
    }
  }
  if (simulated) {
    list.push({
      key: "workers",
      label: "Simulation workers",
      value: String(metrics.workers),
      title: "The workers which simulate replicates, each a thread with an engine of its own",
    });
  }
  list.push({
    key: "analysis-workers",
    label: "Analysis workers",
    value: String(metrics.analysisWorkers),
    title:
      "The workers which test the sample, each a thread with a part of its times: never more than the times",
  });
  return list;
});

interface Part {
  key: string;
  label: string;
  seconds: number;
  /** The colour of the part of the bar and of its mark. */
  colour: string;
}

const parts = computed<Part[]>(() => {
  const { compile, load, simulation, analysis } = props.metrics.seconds;
  const all: Part[] = [];
  if (compile !== null) {
    all.push({ key: "compile", label: "Compile", seconds: compile, colour: "var(--time-compile)" });
  }
  if (props.metrics.workers > 0) {
    all.push(
      { key: "load", label: "Load", seconds: load, colour: "var(--time-load)" },
      { key: "simulation", label: "Simulation", seconds: simulation, colour: "var(--chart-1)" },
    );
  }
  all.push({ key: "analysis", label: "Analysis", seconds: analysis, colour: "var(--chart-2)" });
  return all;
});

const total = computed(() => totalSeconds(props.metrics));
/** The parts the bar draws: one of less than a hundredth of the time is no mark but a speck. */
const drawn = computed(() => parts.value.filter((part) => part.seconds >= 0.01 * total.value));
/**
 * The seconds which fill one unit of the bar. Marks which grow by less than one in sum
 * leave a part of the bar empty, as the seconds of a run of less than a second do.
 */
const unit = computed(() => Math.min(...drawn.value.map((part) => part.seconds)) || 1);
const summary = computed(
  () =>
    `${duration(total.value)}: ` +
    parts.value.map((part) => `${part.label.toLowerCase()} ${duration(part.seconds)}`).join(", "),
);
</script>

<template>
  <div data-metrics class="min-w-0">
    <dl class="grid grid-cols-2 gap-x-6 gap-y-3 tabular-nums sm:grid-cols-4">
      <div v-for="fact in facts" :key="fact.key" class="min-w-0" :title="fact.title">
        <dt class="type-note">{{ fact.label }}</dt>
        <dd
          :data-metric="fact.key"
          class="truncate text-base font-semibold text-slate-900 dark:text-slate-100"
        >
          {{ fact.value }}
        </dd>
      </div>
    </dl>

    <div class="mt-5">
      <div class="flex items-baseline justify-between gap-3 text-xs">
        <span class="text-slate-500 dark:text-slate-400">Time</span>
        <span
          data-metric="time"
          class="font-medium text-slate-700 tabular-nums dark:text-slate-200"
        >
          {{ duration(total) }}
        </span>
      </div>
      <div
        class="mt-1.5 flex h-2.5 gap-px overflow-hidden rounded-full bg-slate-100 dark:bg-slate-800"
        role="img"
        :aria-label="`Time of the run, ${summary}`"
      >
        <span
          v-for="part in drawn"
          :key="part.key"
          class="h-full"
          :style="{ flexGrow: part.seconds / unit, flexBasis: 0, background: part.colour }"
        />
      </div>
      <dl
        class="mt-2 flex flex-wrap gap-x-5 gap-y-1 text-xs text-slate-500 tabular-nums dark:text-slate-400"
      >
        <div v-for="part in parts" :key="part.key" class="flex items-center gap-1.5">
          <span class="size-2 shrink-0 rounded-full" :style="{ background: part.colour }" />
          <dt>{{ part.label }}</dt>
          <dd
            :data-time="part.key"
            :data-seconds="part.seconds.toFixed(4)"
            class="font-medium text-slate-700 dark:text-slate-200"
          >
            {{ duration(part.seconds) }}
          </dd>
        </div>
      </dl>
    </div>
  </div>
</template>
