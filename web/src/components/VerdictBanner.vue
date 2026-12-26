<script setup lang="ts">
import { CircleAlertIcon, CircleCheckIcon } from "@lucide/vue";

defineProps<{ good: boolean; title: string }>();
</script>

<template>
  <div
    data-verdict
    :data-good="good"
    role="status"
    class="flex gap-3 rounded-lg border px-4 py-4"
    :class="
      good
        ? 'border-emerald-300 bg-emerald-50 dark:border-emerald-800 dark:bg-emerald-950/40'
        : 'border-amber-300 bg-amber-50 dark:border-amber-800 dark:bg-amber-950/40'
    "
  >
    <component
      :is="good ? CircleCheckIcon : CircleAlertIcon"
      class="mt-0.5 size-5 shrink-0"
      :class="
        good ? 'text-emerald-600 dark:text-emerald-400' : 'text-amber-600 dark:text-amber-400'
      "
    />
    <div class="min-w-0 flex-1">
      <p class="font-semibold text-slate-900 dark:text-slate-100">{{ title }}</p>
      <div class="mt-0.5 text-sm text-slate-700 dark:text-slate-300"><slot /></div>
      <dl
        v-if="$slots.facts"
        class="mt-3 grid grid-cols-2 gap-x-6 gap-y-3 text-sm tabular-nums sm:flex sm:flex-wrap sm:gap-x-10"
      >
        <slot name="facts" />
      </dl>
    </div>
  </div>
</template>
