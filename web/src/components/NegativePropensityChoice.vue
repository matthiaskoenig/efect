<script setup lang="ts">
import { computed, useId } from "vue";

import type { NegativePropensity } from "../engine/request";

/** `curator`: the setting is the one of the modeler, which a report does not hold. */
defineProps<{ curator?: boolean }>();

const setting = defineModel<NegativePropensity>({ required: true });
const reverse = computed({
  get: () => setting.value === "reverse",
  set: (on: boolean) => {
    setting.value = on ? "reverse" : "error";
  },
});
const id = useId();
</script>

<template>
  <div
    data-negative-propensity
    class="flex gap-2.5 rounded-md border px-3 py-2.5 text-sm has-focus-visible:outline-2 has-focus-visible:outline-offset-1 has-focus-visible:outline-brand-500"
    :class="
      reverse
        ? 'border-brand-500 bg-brand-50 dark:border-brand-500 dark:bg-brand-700/15'
        : 'border-slate-300 dark:border-slate-700'
    "
  >
    <input
      :id="id"
      v-model="reverse"
      type="checkbox"
      :aria-describedby="`${id}-text`"
      class="mt-0.5 size-4 shrink-0 accent-brand-600"
    />
    <div class="min-w-0">
      <label :for="id" class="block cursor-pointer font-medium text-slate-800 dark:text-slate-100">
        Fire a negative kinetic law in reverse
      </label>
      <div :id="`${id}-text`" class="mt-1 space-y-1.5 text-xs text-slate-500 dark:text-slate-400">
        <p>
          Off, a kinetic law which becomes negative ends the run with an error. On, its reaction
          fires in the reverse direction with the absolute value of the law as its propensity, so a
          model which writes a reversible reaction as one net rate runs.
        </p>
        <p>
          This is exact only when the net law is forward minus backward mass action and one of the
          two directions vanishes. Where both are active, the firings which cancel are left out: the
          noise is smaller than the one of the two reactions, and nothing fires at an equilibrium.
        </p>
        <p v-if="curator">
          Use the setting of the modeler: a report does not hold it, and another setting is another
          model.
        </p>
      </div>
    </div>
  </div>
</template>
