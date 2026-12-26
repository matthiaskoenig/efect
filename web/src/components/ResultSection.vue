<script setup lang="ts">
defineProps<{ title: string }>();
</script>

<template>
  <section class="min-w-0">
    <h3 class="text-sm font-semibold text-slate-800 dark:text-slate-100">{{ title }}</h3>
    <p v-if="$slots.note" class="mt-1 max-w-prose text-xs text-slate-500 dark:text-slate-400">
      <slot name="note" />
    </p>
    <div class="mt-3"><slot /></div>
  </section>
</template>
