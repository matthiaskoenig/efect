<script setup lang="ts">
import { FileCheckIcon } from "@lucide/vue";

import type { Model } from "../model/source";

defineProps<{ model: Model }>();

const kilobytes = (bytes: number) => `${Math.max(1, Math.round(bytes / 1024))} kB`;
</script>

<template>
  <p
    data-opened
    class="flex items-center gap-2.5 rounded-md border border-brand-200 bg-brand-50 px-4 py-3 text-sm text-slate-700 dark:border-brand-800 dark:bg-brand-950/40 dark:text-slate-200"
  >
    <FileCheckIcon class="size-4 shrink-0 text-brand-600 dark:text-brand-300" />
    <span class="min-w-0 truncate">
      <span class="font-medium">{{ model.name }}</span>
      <span class="text-slate-500 dark:text-slate-400">
        &middot; {{ kilobytes(model.bytes) }} &middot; {{ model.origin }} &middot;
        {{ model.info.variables.length }}
        {{ model.info.variables.length === 1 ? "state" : "states" }}
      </span>
    </span>
  </p>
</template>
