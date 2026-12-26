<script setup lang="ts">
import { ref } from "vue";

withDefaults(
  defineProps<{
    /** What to drop, e.g. "an SBML model". */
    what: string;
    /** The extensions the picker offers. */
    accept: string;
    compact?: boolean;
  }>(),
  { compact: false },
);

const emit = defineEmits<{ file: [file: File] }>();

const over = ref(false);
const input = ref<HTMLInputElement | null>(null);

function take(files: FileList | null): void {
  const file = files?.[0];
  if (file !== undefined) {
    emit("file", file);
  }
  // the same file can be chosen again
  if (input.value !== null) {
    input.value.value = "";
  }
}

function onDrop(event: DragEvent): void {
  over.value = false;
  take(event.dataTransfer?.files ?? null);
}
</script>

<template>
  <div
    class="rounded-lg border-2 border-dashed px-6 text-center transition-colors"
    :class="[
      over
        ? 'border-brand-500 bg-brand-50 dark:bg-brand-700/10'
        : 'border-slate-300 dark:border-slate-700',
      compact ? 'py-5' : 'py-10',
    ]"
    @dragover.prevent="over = true"
    @dragleave="over = false"
    @drop.prevent="onDrop"
  >
    <p class="text-sm text-slate-600 dark:text-slate-300">
      Drop {{ what }} here, or
      <button
        type="button"
        class="font-medium text-brand-700 underline decoration-brand-300 underline-offset-2 hover:text-brand-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500 dark:text-brand-300"
        @click="input?.click()"
      >
        choose a file
      </button>
    </p>
    <p class="mt-1 text-xs text-slate-500 dark:text-slate-400">
      It stays in your browser. Nothing is uploaded.
    </p>
    <input
      ref="input"
      type="file"
      :accept="accept"
      class="sr-only"
      tabindex="-1"
      @change="take(($event.target as HTMLInputElement).files)"
    />
  </div>
</template>
