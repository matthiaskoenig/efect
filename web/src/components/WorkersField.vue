<script setup lang="ts">
// The resources of a run: how many workers (threads of the processor) simulate and analyse.
// The choice is a setting of the page, kept for the next visit.

import { useId } from "vue";

import { useSettingsStore } from "../stores/settings";

const settings = useSettingsStore();
const id = useId();
</script>

<template>
  <div class="min-w-0">
    <label :for="id" class="block type-label">Workers</label>
    <select
      :id="id"
      v-model="settings.workers"
      data-workers
      class="mt-1 block w-full rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-900 tabular-nums focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
    >
      <option value="max">Maximum ({{ settings.cores }})</option>
      <option v-for="n in settings.cores" :key="n" :value="n">{{ n }}</option>
    </select>
    <p class="mt-1 type-note">CPU threads of the simulation and the analysis.</p>
  </div>
</template>
