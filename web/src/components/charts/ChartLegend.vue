<script setup lang="ts">
/** An entry of a legend: a line, a dashed line, a band or a dot in the ink of its series. */
export interface LegendEntry {
  label: string;
  color: string;
  mark: "line" | "dash" | "band" | "dot";
  opacity?: number;
}

defineProps<{ entries: LegendEntry[] }>();
</script>

<template>
  <ul class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-slate-600 dark:text-slate-300">
    <li v-for="entry in entries" :key="entry.label" class="flex items-center gap-1.5">
      <svg width="22" height="10" aria-hidden="true" class="shrink-0">
        <rect
          v-if="entry.mark === 'band'"
          x="0"
          y="1"
          width="22"
          height="8"
          rx="2"
          :fill="entry.color"
          :opacity="entry.opacity ?? 0.3"
        />
        <circle v-else-if="entry.mark === 'dot'" cx="11" cy="5" r="4" :fill="entry.color" />
        <line
          v-else
          x1="0"
          x2="22"
          y1="5"
          y2="5"
          :stroke="entry.color"
          stroke-width="2"
          :stroke-dasharray="entry.mark === 'dash' ? '5 3' : undefined"
          :opacity="entry.opacity ?? 1"
        />
      </svg>
      {{ entry.label }}
    </li>
  </ul>
</template>
