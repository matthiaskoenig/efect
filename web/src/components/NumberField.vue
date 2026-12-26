<script setup lang="ts">
import { useId } from "vue";

defineProps<{ label: string; hint?: string; min?: number; max?: number; step?: number | "any" }>();

/** An empty field is no number: it reads as NaN, which the form names as its problem. */
const value = defineModel<number>({ required: true });
const id = useId();

function onInput(event: Event): void {
  const text = (event.target as HTMLInputElement).value;
  value.value = text.trim() === "" ? Number.NaN : Number(text);
}
</script>

<template>
  <div class="min-w-0">
    <label :for="id" class="block text-sm font-medium text-slate-700 dark:text-slate-200">
      {{ label }}
    </label>
    <input
      :id="id"
      type="number"
      inputmode="decimal"
      :value="Number.isNaN(value) ? '' : value"
      :min="min"
      :max="max"
      :step="step ?? 'any'"
      class="mt-1 block w-full rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-900 tabular-nums focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-offset-0 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
      @input="onInput"
    />
    <p v-if="hint" class="mt-1 text-xs text-slate-500 dark:text-slate-400">{{ hint }}</p>
  </div>
</template>
