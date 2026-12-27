<script setup lang="ts">
defineProps<{ label: string }>();
</script>

<template>
  <div class="min-w-0">
    <dt class="type-note">{{ label }}</dt>
    <dd class="truncate text-base font-semibold text-slate-900 dark:text-slate-100">
      <slot />
    </dd>
  </div>
</template>
