<script setup lang="ts">
// Where a run is: the replicates simulated towards the current size, then the test of that
// size, which reports nothing until it is done.

import { LoaderCircleIcon, XIcon } from "@lucide/vue";
import { computed, onBeforeUnmount, ref } from "vue";

import { replicatesPerSecond } from "../engine/metrics";
import type { Progress } from "../engine/session";
import { count, quantity, seconds } from "../model/format";

const props = defineProps<{ progress: Progress | null; curator?: boolean }>();
defineEmits<{ cancel: [] }>();

const started = performance.now();
const elapsed = ref(0);
const timer = setInterval(() => {
  elapsed.value = (performance.now() - started) / 1000;
}, 250);
onBeforeUnmount(() => clearInterval(timer));

const phase = computed(() => {
  const now = props.progress;
  if (now === null || now.phase === "loading") {
    return "Loading the engine and the model";
  }
  if (now.phase === "simulating") {
    return now.calibration
      ? `Simulating ${count(now.size)} calibration replicates`
      : `Simulating ${count(now.size)} replicates`;
  }
  if (now.phase === "testing") {
    if (props.curator) {
      return `Testing ${count(now.simulated)} replicates against the report`;
    }
    if (now.test === "efect") {
      return `Testing the sample of ${count(now.size)} replicates`;
    }
    return now.calibration
      ? "Reading the scale of the variables from the calibration replicates"
      : `Writing the distribution functions of ${count(now.size)} replicates`;
  }
  return "Collecting the results";
});

const fraction = computed(() => {
  const now = props.progress;
  return now === null || now.size === 0 ? 0 : Math.min(1, now.simulated / now.size);
});
/** The rate of the simulations so far, once there is one. */
const rate = computed(() =>
  props.progress === null ? null : replicatesPerSecond(props.progress.metrics),
);
const travelling = computed(() => props.progress?.phase !== "simulating");
</script>

<template>
  <div
    data-progress
    class="rounded-lg border border-slate-200 bg-slate-50 px-4 py-4 dark:border-slate-800 dark:bg-slate-900"
  >
    <div class="flex items-center gap-3">
      <LoaderCircleIcon class="size-4 shrink-0 animate-spin text-brand-600 dark:text-brand-300" />
      <p
        class="min-w-0 flex-1 truncate text-sm font-medium text-slate-800 dark:text-slate-100"
        aria-live="polite"
      >
        {{ phase }}
      </p>
      <button
        data-cancel
        type="button"
        class="flex shrink-0 items-center gap-1 rounded-md border border-slate-300 bg-white px-2.5 py-1 text-sm text-slate-700 hover:border-slate-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200"
        @click="$emit('cancel')"
      >
        <XIcon class="size-4" />
        Cancel
      </button>
    </div>
    <div
      class="mt-3 h-2 overflow-hidden rounded-full bg-slate-200 dark:bg-slate-800"
      role="progressbar"
      :aria-valuenow="travelling ? undefined : Math.round(fraction * 100)"
      aria-valuemin="0"
      aria-valuemax="100"
      :aria-label="phase"
    >
      <div v-if="travelling" class="h-full w-1/3 animate-working rounded-full bg-brand-500" />
      <div
        v-else
        class="h-full rounded-full bg-brand-500 transition-[width] duration-150"
        :style="{ width: `${fraction * 100}%` }"
      />
    </div>
    <dl
      class="mt-3 flex flex-wrap gap-x-8 gap-y-1 text-xs text-slate-500 tabular-nums dark:text-slate-400"
    >
      <div class="flex gap-1.5">
        <dt>Replicates simulated</dt>
        <dd data-simulated class="font-medium text-slate-700 dark:text-slate-200">
          {{ count(progress?.simulated ?? 0) }}
        </dd>
      </div>
      <div v-if="rate !== null" class="flex gap-1.5">
        <dt>Per second</dt>
        <dd data-rate class="font-medium text-slate-700 dark:text-slate-200">
          {{ quantity(rate) }}
        </dd>
      </div>
      <div v-if="!curator && progress?.test === 'efect'" class="flex gap-1.5">
        <dt>Sizes tested</dt>
        <dd class="font-medium text-slate-700 dark:text-slate-200">
          {{ progress?.tests.length ?? 0 }}
        </dd>
      </div>
      <div v-if="progress?.phase === 'testing' && progress.test === 'efect'" class="flex gap-1.5">
        <dt>Evaluations of the test</dt>
        <dd class="font-medium text-slate-700 dark:text-slate-200">
          {{ count(progress.evaluations) }}
        </dd>
      </div>
      <div class="flex gap-1.5">
        <dt>Elapsed</dt>
        <dd class="font-medium text-slate-700 dark:text-slate-200">{{ seconds(elapsed) }}</dd>
      </div>
    </dl>
  </div>
</template>
