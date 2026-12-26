<script setup lang="ts">
import { CheckIcon, XIcon } from "@lucide/vue";

import type { SizeTest } from "../engine/efect";
import { count } from "../model/format";

defineProps<{ tests: SizeTest[]; deviations: number; threshold: number }>();
</script>

<template>
  <div class="overflow-x-auto rounded-lg border border-slate-200 dark:border-slate-800">
    <table data-tests class="w-full text-right text-sm tabular-nums">
      <thead
        class="bg-slate-50 text-xs text-slate-500 dark:bg-slate-900 dark:text-slate-400 [&_th]:px-3 [&_th]:py-2 [&_th]:font-medium [&_th]:whitespace-nowrap"
      >
        <tr>
          <th scope="col" class="text-left">Sample size</th>
          <th scope="col">Mean error</th>
          <th scope="col">Standard deviation</th>
          <th scope="col">Mean + {{ deviations }} sd</th>
          <th scope="col">Evaluations</th>
          <th scope="col" class="text-left">Below {{ threshold }}</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-slate-200 dark:divide-slate-800 [&_td]:px-3 [&_td]:py-2">
        <tr v-for="test in tests" :key="test.size" :data-size="test.size">
          <td class="text-left font-medium text-slate-800 dark:text-slate-100">
            {{ count(test.size) }}
          </td>
          <td>{{ test.mean.toFixed(4) }}</td>
          <td>{{ test.stdev.toFixed(4) }}</td>
          <td>{{ test.statistic.toFixed(4) }}</td>
          <td>{{ count(test.evaluations) }}</td>
          <td class="text-left">
            <span
              class="inline-flex items-center gap-1"
              :class="
                test.accepted
                  ? 'text-emerald-700 dark:text-emerald-400'
                  : 'text-slate-500 dark:text-slate-400'
              "
            >
              <component :is="test.accepted ? CheckIcon : XIcon" class="size-4" />
              {{ test.accepted ? "accepted" : "no" }}
            </span>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
