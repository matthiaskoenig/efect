<script setup lang="ts">
import { DownloadIcon, FileCheckIcon, PlayIcon } from "@lucide/vue";
import { computed, onMounted, ref } from "vue";

import ActionButton from "../components/ActionButton.vue";
import AlertNote from "../components/AlertNote.vue";
import DropZone from "../components/DropZone.vue";
import MethodChoice from "../components/MethodChoice.vue";
import NegativePropensityChoice from "../components/NegativePropensityChoice.vue";
import SystemSizeField from "../components/SystemSizeField.vue";
import ModelCard from "../components/ModelCard.vue";
import NumberField from "../components/NumberField.vue";
import ResultSection from "../components/ResultSection.vue";
import RunMetrics from "../components/RunMetrics.vue";
import RunProgress from "../components/RunProgress.vue";
import StepHeading from "../components/StepHeading.vue";
import VerdictBanner from "../components/VerdictBanner.vue";
import VerdictFact from "../components/VerdictFact.vue";
import EcfChart from "../components/charts/EcfChart.vue";
import EdfChart from "../components/charts/EdfChart.vue";
import { count, pLabel, pValue, seconds, significant } from "../model/format";
import { useCuratorStore } from "../stores/curator";
import { useModelerStore } from "../stores/modeler";

const curator = useCuratorStore();
const modeler = useModelerStore();

onMounted(() => {
  if (modeler.examples.length === 0) {
    void modeler.fetchExamples();
  }
});

/** The example whose report and model the select loads. */
const example = ref("");

async function chooseExample(): Promise<void> {
  const found = modeler.examples.find((entry) => entry.id === example.value);
  if (found !== undefined) {
    await curator.openExample(found);
  }
}

const running = computed(() => curator.status === "running");
const summary = computed(() => curator.loaded?.summary ?? null);

/** The name of the test of the report, as the page says it. */
const testName = computed(
  () =>
    ({ efect: "EFECT", ks: "Distribution functions", joint: "Joint distribution" })[
      summary.value?.test ?? "efect"
    ],
);

/** A list of bars: values with their share of the largest, the largest first. */
function bars(values: { name: string; value: number; note?: string }[]) {
  const most = Math.max(...values.map((entry) => entry.value), Number.MIN_VALUE);
  return values
    .map((entry) => ({ ...entry, share: entry.value / most }))
    .sort((a, b) => b.value - a.value);
}

/**
 * What differs between the sample and the report, by variable: the EFECT errors, or the
 * largest differences of the distribution functions. Of the test `joint`, the directions
 * which differ most.
 */
const differences = computed(() => {
  const found = curator.result;
  const names = curator.loaded?.report.variableNames ?? [];
  if (found === null) {
    return [];
  }
  const named = (values: number[]) =>
    bars(values.map((value, index) => ({ name: names[index] ?? String(index), value })));
  if (found.test === "efect") {
    return named(found.comparison.variable_errors);
  }
  if (found.comparison.test === "ks") {
    return named(found.comparison.variable_statistics);
  }
  return bars(
    found.comparison.directions.map((direction, index) => ({
      name: `direction ${index + 1}`,
      value: direction.statistic,
      note: pLabel(direction.adjusted),
    })),
  ).slice(0, 8);
});

/** The comparison of the tests `ks` and `joint`, and the largest difference as a text. */
const distribution = computed(() => {
  const found = curator.result;
  if (found === null || found.test === "efect") {
    return null;
  }
  const { comparison } = found;
  const hypotheses =
    comparison.test === "ks"
      ? comparison.cells.length
      : comparison.directions.length + comparison.constants.length;
  // a compressed function of a report bounds the difference from both sides
  const difference =
    comparison.upper > comparison.statistic
      ? `${significant(comparison.statistic)} to ${significant(comparison.upper)}`
      : significant(comparison.statistic);
  // the level of the report: of the sample size, not of the test of the curator
  const reported = curator.loaded?.summary;
  const tolerated = {
    alpha: reported !== undefined && reported.test !== "efect" ? reported.alpha : comparison.alpha,
    text: comparison.within_tolerance
      ? "kept"
      : comparison.exceeds_tolerance
        ? "exceeded"
        : "not resolved",
  };
  return { comparison, hypotheses, difference, tolerated, worst: found.worst };
});
</script>

<template>
  <section class="mx-auto max-w-5xl px-6 py-12">
    <h1 class="text-3xl font-semibold tracking-tight text-slate-900 dark:text-slate-100">
      Test whether a simulation reproduces a report
    </h1>
    <p class="mt-3 max-w-prose text-slate-600 dark:text-slate-300">
      A curator simulates an independent sample and compares it with the report of a modeler, by the
      test of the report: characteristic functions (EFECT), distribution functions, or projections
      of whole trajectories. The results are reproduced when a difference this large is expected by
      chance (p-value of 0.05 or more).
    </p>

    <!-- Step 1 -->
    <section data-step="report" class="mt-10">
      <StepHeading :step="1">Provide the report</StepHeading>
      <div class="mt-5 space-y-5 border-slate-200 sm:border-l sm:pl-8 dark:border-slate-800">
        <DropZone
          data-drop="report"
          what="a report (JSON)"
          accept=".json"
          compact
          @file="curator.openReportFile"
        />
        <div v-if="modeler.examples.length > 0" class="flex flex-wrap items-center gap-3">
          <label for="curator-example" class="text-sm text-slate-600 dark:text-slate-300">
            Or the report and the model of an example
          </label>
          <select
            id="curator-example"
            v-model="example"
            data-curator-example
            class="max-w-full rounded-md border border-slate-300 bg-white py-1.5 pr-8 pl-2.5 text-sm focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900"
            @change="chooseExample()"
          >
            <option value="" disabled>Choose an example</option>
            <option v-for="entry in modeler.examples" :key="entry.id" :value="entry.id">
              {{ entry.title }}
            </option>
          </select>
        </div>
        <AlertNote v-if="curator.reportError !== null" data-report-error>
          {{ curator.reportError }}
        </AlertNote>
        <div
          v-if="curator.loaded !== null && summary !== null"
          data-report
          class="rounded-md border border-brand-200 bg-brand-50 px-4 py-3 text-sm dark:border-brand-800 dark:bg-brand-950/40"
        >
          <p class="flex items-center gap-2.5 text-slate-700 dark:text-slate-200">
            <FileCheckIcon class="size-4 shrink-0 text-brand-600 dark:text-brand-300" />
            <span class="min-w-0 truncate font-medium">{{ curator.loaded.name }}</span>
          </p>
          <dl
            class="mt-2 grid grid-cols-2 gap-x-6 gap-y-2 text-xs text-slate-500 tabular-nums sm:grid-cols-5 dark:text-slate-400 [&_dd]:truncate [&_dd]:text-sm [&_dd]:font-medium [&_dd]:text-slate-800 dark:[&_dd]:text-slate-100"
          >
            <div class="min-w-0">
              <dt>Test</dt>
              <dd data-report-test>{{ testName }}</dd>
            </div>
            <div class="min-w-0">
              <dt>Sample size</dt>
              <dd>{{ count(summary.sample_size) }}</dd>
            </div>
            <div v-if="summary.test === 'efect'" class="min-w-0">
              <dt>EFECT error</dt>
              <dd>
                {{ significant(summary.error_mean) }} &plusmn;
                {{ significant(summary.error_stdev, 2) }}
              </dd>
            </div>
            <div v-else class="min-w-0">
              <dt>Tolerance</dt>
              <dd>
                {{ summary.tolerance }} over {{ count(summary.hypotheses) }}
                {{ summary.test === "ks" ? "cells" : "functions" }}
              </dd>
            </div>
            <div class="min-w-0">
              <dt>Variables</dt>
              <dd :title="summary.variables.join(', ')">{{ summary.variables.join(", ") }}</dd>
            </div>
            <div class="min-w-0">
              <dt>Times</dt>
              <dd>
                {{ summary.times.length }} from {{ significant(summary.times[0] ?? 0, 4) }} to
                {{ significant(summary.times.at(-1) ?? 0, 4) }}
              </dd>
            </div>
          </dl>
        </div>
      </div>
    </section>

    <!-- Step 2 -->
    <section data-step="sample" class="mt-12">
      <StepHeading :step="2" :active="curator.loaded !== null">Provide your sample</StepHeading>
      <div class="mt-5 space-y-5 border-slate-200 sm:border-l sm:pl-8 dark:border-slate-800">
        <fieldset :disabled="running" class="min-w-0 space-y-5">
          <div
            role="tablist"
            aria-label="Source of the sample"
            class="inline-flex rounded-md border border-slate-300 p-0.5 text-sm dark:border-slate-700"
          >
            <button
              v-for="choice in [
                { value: 'model' as const, label: 'Simulate the model here' },
                { value: 'csv' as const, label: 'Sample of another simulator' },
              ]"
              :key="choice.value"
              type="button"
              role="tab"
              :data-kind="choice.value"
              :aria-selected="curator.kind === choice.value"
              class="rounded px-3 py-1.5 font-medium focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-brand-500"
              :class="
                curator.kind === choice.value
                  ? 'bg-brand-100 text-brand-800 dark:bg-brand-700/30 dark:text-brand-100'
                  : 'text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white'
              "
              @click="curator.kind = choice.value"
            >
              {{ choice.label }}
            </button>
          </div>

          <template v-if="curator.kind === 'model'">
            <DropZone
              data-drop="model"
              what="the SBML model of the report"
              accept=".xml,.sbml"
              compact
              @file="curator.openModelFile"
            />
            <p v-if="curator.opening" class="text-sm text-slate-500 dark:text-slate-400">
              Compiling the model...
            </p>
            <ModelCard v-if="curator.model !== null" :model="curator.model" />
            <template v-if="curator.model !== null">
              <MethodChoice v-model="curator.method" />
              <NegativePropensityChoice
                v-if="curator.method === 'gillespie'"
                v-model="curator.negativePropensity"
                curator
              />
              <SystemSizeField
                v-if="curator.method === 'gillespie'"
                v-model="curator.systemSize"
                curator
              />
              <div class="grid grid-cols-2 gap-x-6 sm:grid-cols-3">
                <NumberField
                  v-model="curator.seed"
                  label="Seed"
                  hint="Not the seed of the report: the same seed repeats its replicates."
                  :min="0"
                  :step="1"
                  class="col-span-2 sm:col-span-1"
                />
              </div>
            </template>
          </template>
          <template v-else>
            <DropZone
              data-drop="csv"
              what="a sample (CSV)"
              accept=".csv"
              compact
              @file="curator.openCsvFile"
            />
            <p class="max-w-prose text-xs text-slate-500 dark:text-slate-400">
              Comma separated values with the header
              <code class="font-mono">replicate,time,&lt;variables&gt;</code>: the variables and the
              times of the report, and
              {{
                curator.size === null
                  ? "the replicates its test takes"
                  : `${count(curator.size)} replicates`
              }}
              at least.
            </p>
            <p
              v-if="curator.csv !== null"
              data-csv
              class="flex items-center gap-2.5 rounded-md border border-brand-200 bg-brand-50 px-4 py-3 text-sm text-slate-700 dark:border-brand-800 dark:bg-brand-950/40 dark:text-slate-200"
            >
              <FileCheckIcon class="size-4 shrink-0 text-brand-600 dark:text-brand-300" />
              <span class="min-w-0 truncate font-medium">{{ curator.csv.name }}</span>
            </p>
          </template>
          <AlertNote v-if="curator.sourceError !== null">{{ curator.sourceError }}</AlertNote>
        </fieldset>

        <div class="flex flex-wrap items-center gap-4">
          <ActionButton
            data-run
            primary
            :disabled="running || curator.problem !== null"
            @click="curator.start()"
          >
            <PlayIcon class="size-4" />
            Test the report
          </ActionButton>
          <p
            v-if="curator.problem !== null"
            data-problem
            class="text-sm text-slate-500 dark:text-slate-400"
          >
            {{ curator.problem }}
          </p>
          <p
            v-else-if="curator.kind === 'model' && curator.size !== null"
            data-curator-size
            class="text-sm text-slate-500 dark:text-slate-400"
          >
            Simulates {{ count(curator.size) }} replicates.
          </p>
        </div>
      </div>
    </section>

    <!-- Step 3 -->
    <section data-step="results" class="mt-12">
      <StepHeading :step="3" :active="curator.status !== 'idle'">Results</StepHeading>
      <div class="mt-5 space-y-8 border-slate-200 sm:border-l sm:pl-8 dark:border-slate-800">
        <p v-if="curator.status === 'idle'" class="text-sm text-slate-500 dark:text-slate-400">
          The verdict and the comparison with the report appear here.
        </p>
        <RunProgress
          v-if="running"
          curator
          :progress="curator.progress"
          @cancel="curator.cancel()"
        />
        <AlertNote v-if="curator.status === 'failed'" data-run-error>
          The test failed: {{ curator.error }}
        </AlertNote>

        <template v-if="curator.result !== null">
          <VerdictBanner
            :good="curator.result.comparison.reproduced"
            :title="
              curator.result.comparison.reproduced
                ? 'The report is reproduced'
                : 'The report is not reproduced'
            "
          >
            <template v-if="curator.result.test === 'efect'">
              <template v-if="curator.result.comparison.reproduced">
                The EFECT error between your sample and the report is as small as the error between
                two halves of your own sample.
              </template>
              <template v-else>
                The EFECT error between your sample and the report is larger than chance explains
                (p-value below {{ curator.result.comparison.alpha }}).
              </template>
            </template>
            <template v-else-if="distribution !== null">
              <template v-if="distribution.comparison.reproduced">
                None of the {{ count(distribution.hypotheses) }} distribution functions of your
                sample differs from the report by more than chance explains.
                <template v-if="distribution.comparison.within_tolerance">
                  The largest difference is within the tolerance of the report,
                  {{ distribution.comparison.tolerance }}.
                </template>
                <template v-else-if="distribution.comparison.exceeds_tolerance">
                  The largest difference is above the tolerance of the report,
                  {{ distribution.comparison.tolerance }}, which two samples of the model exceed
                  with a probability of {{ distribution.tolerated.alpha }} at most.
                </template>
                <template v-else>
                  The functions of the report, which are stored as quantiles, do not resolve whether
                  the largest difference is within its tolerance,
                  {{ distribution.comparison.tolerance }}.
                </template>
              </template>
              <template v-else>
                {{ count(distribution.comparison.rejected) }} of the
                {{ count(distribution.hypotheses) }} distribution functions of your sample differ
                from the report by more than chance explains (adjusted p-value below
                {{ distribution.comparison.alpha }}).
              </template>
            </template>
            <template #facts>
              <template v-if="curator.result.test === 'efect'">
                <VerdictFact label="EFECT error">
                  <span data-fact="error">{{ significant(curator.result.comparison.error) }}</span>
                </VerdictFact>
                <VerdictFact label="p-value">
                  <span data-fact="p">{{ pValue(curator.result.comparison.p_value) }}</span>
                </VerdictFact>
                <VerdictFact label="Error of your halves">
                  {{ significant(curator.result.comparison.reproducibility.mean) }} &plusmn;
                  {{ significant(curator.result.comparison.reproducibility.stdev, 2) }}
                </VerdictFact>
              </template>
              <template v-else-if="distribution !== null">
                <VerdictFact label="Largest difference">
                  <span data-fact="statistic">{{ distribution.difference }}</span>
                </VerdictFact>
                <VerdictFact label="p-value">
                  <span data-fact="p">{{ pValue(distribution.comparison.p_value) }}</span>
                </VerdictFact>
                <VerdictFact label="Tolerance">
                  <span data-fact="tolerance">
                    {{ distribution.comparison.tolerance }}, {{ distribution.tolerated.text }}
                  </span>
                </VerdictFact>
                <VerdictFact
                  v-if="distribution.comparison.test === 'joint'"
                  label="Energy distance"
                >
                  {{ significant(distribution.comparison.energy) }}
                </VerdictFact>
              </template>
              <VerdictFact label="Your replicates">{{ count(curator.result.size) }}</VerdictFact>
              <VerdictFact label="Computed in">{{ seconds(curator.result.seconds) }}</VerdictFact>
            </template>
          </VerdictBanner>

          <div>
            <ActionButton data-download="comparison" @click="curator.save()">
              <DownloadIcon class="size-4" />
              Comparison (JSON)
            </ActionButton>
          </div>

          <ResultSection title="Throughput">
            <template #note>
              What this test computed and where its time went, measured in your browser.
            </template>
            <RunMetrics :metrics="curator.result.metrics" />
          </ResultSection>

          <ResultSection
            :title="
              curator.result.test === 'efect'
                ? 'EFECT error of every variable'
                : curator.result.test === 'ks'
                  ? 'Largest difference of every variable'
                  : 'The directions which differ most'
            "
          >
            <template #note>
              <template v-if="curator.result.test === 'efect'">
                The largest distance of the characteristic functions of your sample and of the
                report over the times.
              </template>
              <template v-else-if="curator.result.test === 'ks'">
                The largest difference of the distribution functions of your sample and of the
                report over the times.
              </template>
              <template v-else>
                The difference of the distribution functions of the projections of your sample and
                of the report, with the p-value adjusted over all directions.
              </template>
            </template>
            <ul data-variable-errors class="space-y-1.5 text-sm">
              <li
                v-for="entry in differences"
                :key="entry.name"
                class="grid items-center gap-3"
                :class="
                  entry.note === undefined
                    ? 'grid-cols-[minmax(0,10rem)_minmax(0,1fr)_4.5rem]'
                    : 'grid-cols-[minmax(0,7rem)_minmax(0,1fr)_4.5rem_5.5rem]'
                "
              >
                <span class="truncate font-mono text-xs" :title="entry.name">{{ entry.name }}</span>
                <span class="h-3 rounded-sm bg-slate-100 dark:bg-slate-800">
                  <span
                    class="block h-full rounded-sm"
                    :style="{
                      width: `${Math.max(1, entry.share * 100)}%`,
                      background: 'var(--chart-1)',
                    }"
                  />
                </span>
                <span class="text-right text-slate-700 tabular-nums dark:text-slate-200">
                  {{ significant(entry.value) }}
                </span>
                <span
                  v-if="entry.note !== undefined"
                  class="text-right text-xs text-slate-500 tabular-nums dark:text-slate-400"
                >
                  {{ entry.note }}
                </span>
              </li>
            </ul>
          </ResultSection>

          <ResultSection
            v-if="curator.result.test === 'efect' && curator.reported !== null"
            :title="`Characteristic functions of ${curator.result.comparison.variable} at the time ${significant(curator.result.comparison.time, 4)}`"
          >
            <template #note>
              The variable and the time where your sample and the report differ most.
            </template>
            <EcfChart
              :series="[
                { name: 'report', ecf: curator.reported },
                { name: 'your sample', ecf: curator.result.own },
              ]"
            />
          </ResultSection>

          <ResultSection
            v-if="distribution !== null && distribution.worst !== null"
            :title="`Distribution functions of ${distribution.worst.where}`"
          >
            <template #note>
              <template v-if="distribution.comparison.test === 'ks'">
                The variable and the time where your sample and the report differ most.
              </template>
              <template v-else>
                The projection in which your sample and the report differ most.
              </template>
            </template>
            <EdfChart
              :series="[
                { name: 'report', edf: distribution.worst.first },
                { name: 'your sample', edf: distribution.worst.second },
              ]"
              :x-label="distribution.worst.axis"
            />
          </ResultSection>
        </template>
      </div>
    </section>
  </section>
</template>
