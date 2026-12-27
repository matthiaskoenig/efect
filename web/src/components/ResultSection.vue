<script setup lang="ts">
defineProps<{ title: string }>();
</script>

<template>
  <section class="min-w-0">
    <h3 class="type-subheading">{{ title }}</h3>
    <p v-if="$slots.note" class="running-text type-body mt-1">
      <slot name="note" />
    </p>
    <div class="mt-3"><slot /></div>
  </section>
</template>
