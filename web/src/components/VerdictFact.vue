<script setup lang="ts">
defineProps<{ label: string }>();
</script>

<template>
  <div class="min-w-0">
    <dt class="text-xs text-slate-500 dark:text-slate-400">{{ label }}</dt>
    <dd class="truncate text-base font-semibold text-slate-900 dark:text-slate-100">
      <slot />
    </dd>
  </div>
</template>
