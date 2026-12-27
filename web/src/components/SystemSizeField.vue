<script setup lang="ts">
import { useId } from "vue";

import type { SystemSize } from "../engine/request";

/** `curator`: the setting is the one of the modeler, which a report does not hold. */
defineProps<{ curator?: boolean }>();

/**
 * `null` for the empty field, the model as it is written. What is typed and is no number
 * reads as NaN, which the form names as its problem.
 */
const size = defineModel<SystemSize>({ required: true });
const id = useId();

function onInput(event: Event): void {
  const input = event.target as HTMLInputElement;
  if (input.value.trim() !== "") {
    size.value = Number(input.value);
  } else {
    // a number field gives "" for text which is no number too, and says so in its validity
    size.value = input.validity.badInput ? Number.NaN : null;
  }
}
</script>

<template>
  <div
    data-system-size
    class="rounded-md border px-3 py-2.5 text-sm"
    :class="
      size === null
        ? 'border-slate-300 dark:border-slate-700'
        : 'border-brand-500 bg-brand-50 dark:border-brand-500 dark:bg-brand-700/15'
    "
  >
    <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
      <label :for="id" class="font-medium text-slate-800 dark:text-slate-100">
        System size <span class="font-normal text-slate-500 dark:text-slate-400">&omega;</span>
      </label>
      <input
        :id="id"
        type="number"
        inputmode="decimal"
        :value="size === null || Number.isNaN(size) ? '' : size"
        min="0"
        step="any"
        placeholder="not set"
        :aria-describedby="`${id}-text`"
        class="block w-40 rounded-md border border-slate-300 bg-white px-2.5 py-1 text-sm text-slate-900 tabular-nums placeholder:text-slate-400 focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-offset-0 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100 dark:placeholder:text-slate-500"
        @input="onInput"
      />
    </div>
    <div :id="`${id}-text`" class="mt-1.5 space-y-1.5 text-xs text-slate-500 dark:text-slate-400">
      <p>
        Not set, the amounts of the model are the particles. With a system size &omega;, a value x
        of the model stands for &omega;&nbsp;&middot;&nbsp;x particles: the propensity of a reaction
        is &omega; times its kinetic law, and a firing changes x by the stoichiometry over &omega;.
        So a model of rate equations, whose amounts are on the scale of concentrations, runs. The
        outputs stay in the units of the model.
      </p>
      <p>
        The initial amounts must be whole numbers of particles. The simulation is the exact one of
        the particles for kinetic laws of the order 0 and 1; a law of a higher order in one species
        differs from it by terms of the order 1/&omega;.
      </p>
      <p v-if="curator">
        Use the system size of the modeler: a report does not hold it, and another size is another
        model.
      </p>
    </div>
  </div>
</template>
