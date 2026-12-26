<script setup lang="ts">
withDefaults(defineProps<{ step: number; active?: boolean }>(), { active: true });
</script>

<template>
  <h2 class="flex items-center gap-2.5 text-lg font-semibold text-slate-900 dark:text-slate-100">
    <span
      class="flex size-6 shrink-0 items-center justify-center rounded-full text-sm font-semibold"
      :class="
        !active
          ? 'bg-slate-200 text-slate-500 dark:bg-slate-800 dark:text-slate-400'
          : 'bg-brand-600 text-white'
      "
      >{{ step }}</span
    >
    <slot />
  </h2>
</template>
