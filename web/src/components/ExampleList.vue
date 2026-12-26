<script setup lang="ts">
import type { Example } from "../model/examples";

defineProps<{ examples: Example[]; chosen?: string | null }>();
defineEmits<{ choose: [example: Example] }>();
</script>

<template>
  <ul class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
    <li v-for="example in examples" :key="example.id" class="min-w-0">
      <button
        :data-example="example.id"
        type="button"
        :title="example.description"
        class="flex h-full w-full flex-col rounded-md border px-3 py-2 text-left hover:border-brand-500 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500"
        :class="
          chosen === example.id
            ? 'border-brand-500 bg-brand-50 dark:bg-brand-700/15'
            : 'border-slate-200 dark:border-slate-800'
        "
        @click="$emit('choose', example)"
      >
        <span class="w-full truncate text-sm font-medium text-slate-800 dark:text-slate-100">
          {{ example.title }}
        </span>
        <span class="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
          {{ example.method === "gillespie" ? "Gillespie" : "Distributions" }}
          &middot; {{ example.variables.length }}
          {{ example.variables.length === 1 ? "variable" : "variables" }}
        </span>
      </button>
    </li>
  </ul>
</template>
