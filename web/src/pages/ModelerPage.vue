<script setup lang="ts">
import { ArrowRightIcon, ChevronRightIcon, DownloadIcon, PlayIcon } from "@lucide/vue";
import { computed, onMounted } from "vue";
import { useRouter } from "vue-router";

import ActionButton from "../components/ActionButton.vue";
import AlertNote from "../components/AlertNote.vue";
import DropZone from "../components/DropZone.vue";
import EcfPanel from "../components/EcfPanel.vue";
import EdfPanel from "../components/EdfPanel.vue";
import ExampleList from "../components/ExampleList.vue";
import MethodChoice from "../components/MethodChoice.vue";
import NegativePropensityChoice from "../components/NegativePropensityChoice.vue";
import SystemSizeField from "../components/SystemSizeField.vue";
import ModelCard from "../components/ModelCard.vue";
import NumberField from "../components/NumberField.vue";
import ResultSection from "../components/ResultSection.vue";
import RunMetrics from "../components/RunMetrics.vue";
import RunProgress from "../components/RunProgress.vue";
import StepHeading from "../components/StepHeading.vue";
import TestChoice from "../components/TestChoice.vue";
import TestsTable from "../components/TestsTable.vue";
import TrajectoryGrid from "../components/TrajectoryGrid.vue";
import VariablePicker from "../components/VariablePicker.vue";
import VerdictBanner from "../components/VerdictBanner.vue";
import VerdictFact from "../components/VerdictFact.vue";
import EdfChart from "../components/charts/EdfChart.vue";
import ErrorChart from "../components/charts/ErrorChart.vue";
import type { JointReport, KsReport } from "../engine/efect";
import { count, pLabel, pValue, seconds, significant } from "../model/format";
import { exampleFromQuery } from "../model/examples";
import type { ModelVariable } from "../model/model";
import { useCuratorStore } from "../stores/curator";
import { useModelerStore } from "../stores/modeler";

const modeler = useModelerStore();
const curator = useCuratorStore();
const router = useRouter();

// A link can carry an example: ?example=ID, before the hash so it survives hash routing.
onMounted(async () => {
  await modeler.fetchExamples();
  const id = exampleFromQuery(window.location.search);
  if (id !== null && modeler.model === null) {
    await modeler.openExample(id);
  }
});

/** The states of the model, and whatever else is chosen (an example may choose a parameter). */
const choices = computed<ModelVariable[]>(() => {
  const states = modeler.model?.info.variables ?? [];
  const foreign = modeler.form.variables.filter((id) => !states.some((state) => state.id === id));
  return [...states, ...foreign.map((id) => ({ id, species: false }))];
});

const running = computed(() => modeler.status === "running");
const tests = computed(() => modeler.result?.tests ?? modeler.progress?.tests ?? []);
const powerLaw = computed(() => modeler.result?.powerLaw ?? modeler.progress?.powerLaw ?? null);
// The threshold of the result, not of the form, which a reader may edit after a run.
const threshold = computed(() => modeler.result?.threshold ?? modeler.form.threshold);
const deviations = computed(() => modeler.result?.deviations ?? modeler.form.deviations);
/** The test of the last size, which decides the verdict of the test `efect`. */
const accepted = computed(() => modeler.result?.tests.at(-1));
/** What the tests `ks` and `joint` found, with their report. */
const distribution = computed(() => {
  const found = modeler.result;
  return found === null || found.distribution === null || found.report === null
    ? null
    : { ...found.distribution, test: found.test, report: found.report as KsReport | JointReport };
});
/** The name of the report of the result, as its download says it. */
const reportName = computed(
  () =>
    ({ efect: "EFECT report", ks: "KS report", joint: "Joint report" })[
      modeler.result?.test ?? "efect"
    ],
);

/** Why Gillespie is not the method of this model, when the compiler says so. */
const refused = computed(() =>
  modeler.form.method === "gillespie" ? (modeler.model?.info.refused ?? []) : [],
);

/** Hands the report to the curator of this page, with the model and another seed. */
async function curate(): Promise<void> {
  const { model, result, form } = modeler;
  if (model === null || result === null || result.report === null) {
    return;
  }
  await curator.adopt(
    model.name,
    result.report,
    model,
    form.method,
    form.negativePropensity,
    form.systemSize,
    form.seed,
  );
  await router.push({ name: "curator" });
}
</script>

<template>
  <section class="mx-auto max-w-5xl px-6 py-12">
    <h1 class="text-3xl font-semibold tracking-tight text-slate-900 dark:text-slate-100">
      Test the reproducibility of a stochastic simulation
    </h1>
    <p class="mt-3 max-w-prose text-slate-600 dark:text-slate-300">
      Open an SBML model and this page simulates replicates until their distribution is
      reproducible, then writes the report a curator tests an independent sample against. The whole
      analysis runs here, in your browser.
      <RouterLink :to="{ name: 'about' }" class="text-brand-700 hover:underline dark:text-brand-300"
        >What the tests are.</RouterLink
      >
    </p>

    <!-- Step 1 -->
    <section data-step="model" class="mt-10">
      <StepHeading :step="1">Provide a model</StepHeading>
      <div class="mt-5 space-y-6 border-slate-200 sm:border-l sm:pl-8 dark:border-slate-800">
        <DropZone what="an SBML model" accept=".xml,.sbml" @file="modeler.openFile" />

        <div>
          <h3 class="text-sm font-semibold text-slate-700 dark:text-slate-200">Or an example</h3>
          <p class="mt-1 mb-3 text-xs text-slate-500 dark:text-slate-400">
            Each opens with the setup its reproducibility was tested with.
          </p>
          <AlertNote v-if="modeler.examplesError !== null">{{ modeler.examplesError }}</AlertNote>
          <ExampleList
            v-else
            :examples="modeler.examples"
            :chosen="modeler.model?.origin === 'example' ? modeler.model.name : null"
            @choose="(example) => modeler.openExample(example.id)"
          />
        </div>

        <p
          v-if="modeler.opening"
          data-opening
          class="text-sm text-slate-500 dark:text-slate-400"
          aria-live="polite"
        >
          Compiling the model...
        </p>
        <AlertNote v-if="modeler.openError !== null" data-open-error>
          {{ modeler.openError }}
        </AlertNote>
        <ModelCard v-if="modeler.model !== null" :model="modeler.model" />
      </div>
    </section>

    <!-- Step 2 -->
    <section data-step="setup" class="mt-12">
      <StepHeading :step="2" :active="modeler.model !== null">Set up the simulation</StepHeading>
      <div class="mt-5 border-slate-200 sm:border-l sm:pl-8 dark:border-slate-800">
        <p v-if="modeler.model === null" class="text-sm text-slate-500 dark:text-slate-400">
          Open a model first.
        </p>
        <form v-else class="space-y-6" @submit.prevent="modeler.start()">
          <fieldset :disabled="running" class="min-w-0 space-y-6">
            <MethodChoice v-model="modeler.form.method" />
            <AlertNote v-if="refused.length > 0">
              The method of Gillespie does not simulate this model: {{ refused.join("; ") }}
            </AlertNote>
            <NegativePropensityChoice
              v-if="modeler.form.method === 'gillespie'"
              v-model="modeler.form.negativePropensity"
            />
            <SystemSizeField
              v-if="modeler.form.method === 'gillespie'"
              v-model="modeler.form.systemSize"
            />
            <VariablePicker v-model="modeler.form.variables" :variables="choices" />
            <div class="grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-3">
              <NumberField
                v-model="modeler.form.end"
                :label="
                  modeler.model.info.timeUnit === ''
                    ? 'Simulation end'
                    : `Simulation end (${modeler.model.info.timeUnit})`
                "
                :min="0"
              />
              <NumberField v-model="modeler.form.steps" label="Steps" :min="1" :step="1" />
              <NumberField v-model="modeler.form.seed" label="Seed" :min="0" :step="1" />
            </div>

            <TestChoice v-model="modeler.form.test" />

            <details class="group rounded-md border border-slate-200 dark:border-slate-800">
              <summary
                data-advanced
                class="flex cursor-pointer list-none items-center gap-1.5 px-3 py-2.5 text-sm font-medium text-slate-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500 dark:text-slate-200 [&::-webkit-details-marker]:hidden"
              >
                <ChevronRightIcon class="size-4 transition-transform group-open:rotate-90" />
                Advanced: the test
              </summary>
              <div
                class="grid grid-cols-2 gap-x-6 gap-y-4 border-t border-slate-200 px-3 py-4 sm:grid-cols-3 dark:border-slate-800"
              >
                <template v-if="modeler.form.test === 'efect'">
                  <NumberField
                    v-model="modeler.form.threshold"
                    label="Threshold"
                    hint="Largest accepted EFECT error."
                    :min="0"
                  />
                  <NumberField
                    v-model="modeler.form.deviations"
                    label="Standard deviations"
                    hint="Added to the mean error."
                    :min="0"
                  />
                  <div>
                    <label
                      for="modeler-schedule"
                      class="block text-sm font-medium text-slate-700 dark:text-slate-200"
                    >
                      Sample sizes
                    </label>
                    <select
                      id="modeler-schedule"
                      v-model="modeler.form.schedule"
                      data-schedule
                      class="mt-1 block w-full rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-sm focus:border-brand-500 focus-visible:outline-2 focus-visible:outline-brand-500/40 dark:border-slate-700 dark:bg-slate-900"
                    >
                      <option value="pilot">Pilot, then the predicted size</option>
                      <option value="doubling">Doubling, then a fit</option>
                    </select>
                    <p class="mt-1 text-xs text-slate-500 dark:text-slate-400">
                      How the sizes to test are chosen.
                    </p>
                  </div>
                  <NumberField
                    v-if="modeler.form.schedule === 'pilot'"
                    v-model="modeler.form.pilotSize"
                    label="Pilot size"
                    hint="Its test predicts the size."
                    :min="4"
                    :step="2"
                  />
                  <NumberField
                    v-else
                    v-model="modeler.form.initialSize"
                    label="Initial size"
                    hint="First sample size tested."
                    :min="4"
                    :step="2"
                  />
                  <NumberField
                    v-model="modeler.form.maxSize"
                    label="Largest size"
                    hint="The test gives up beyond it."
                    :min="4"
                    :step="2"
                  />
                  <NumberField
                    v-model="modeler.form.ecfCount"
                    label="ECF evaluations"
                    hint="Points of every ECF."
                    :min="2"
                    :step="1"
                  />
                  <NumberField
                    v-model="modeler.form.ecfPeriods"
                    label="ECF periods"
                    hint="Extent of the ECF domain."
                    :min="0"
                  />
                </template>
                <template v-else>
                  <NumberField
                    v-model="modeler.form.tolerance"
                    label="Tolerance"
                    hint="Largest difference of two distribution functions."
                    :min="0.005"
                    :max="1"
                    :step="0.005"
                  />
                  <NumberField
                    v-model="modeler.form.alpha"
                    label="Level"
                    hint="Chance that two samples exceed the tolerance."
                    :min="0"
                    :max="1"
                    :step="0.01"
                  />
                  <NumberField
                    v-model="modeler.form.knots"
                    label="Knots"
                    hint="Values of a distribution function in the report; 0 keeps all."
                    :min="0"
                    :step="1"
                  />
                  <template v-if="modeler.form.test === 'joint'">
                    <NumberField
                      v-model="modeler.form.directions"
                      label="Directions"
                      hint="Random projections of a replicate."
                      :min="1"
                      :step="1"
                    />
                    <NumberField
                      v-model="modeler.form.calibration"
                      label="Calibration replicates"
                      hint="Give the scale of every variable and time."
                      :min="2"
                      :step="1"
                    />
                  </template>
                </template>
                <NumberField
                  v-model="modeler.form.sigFigs"
                  label="Significant figures"
                  hint="Rounding of the results."
                  :min="1"
                  :max="17"
                  :step="1"
                />
              </div>
            </details>
          </fieldset>

          <div class="flex flex-wrap items-center gap-4">
            <ActionButton
              data-run
              primary
              :disabled="running || modeler.problem !== null"
              @click="modeler.start()"
            >
              <PlayIcon class="size-4" />
              Test the reproducibility
            </ActionButton>
            <p
              v-if="modeler.problem !== null"
              data-problem
              class="text-sm text-amber-700 dark:text-amber-300"
            >
              {{ modeler.problem }}
            </p>
          </div>
        </form>
      </div>
    </section>

    <!-- Step 3 -->
    <section data-step="results" class="mt-12">
      <StepHeading :step="3" :active="modeler.status !== 'idle'">Results</StepHeading>
      <div class="mt-5 space-y-8 border-slate-200 sm:border-l sm:pl-8 dark:border-slate-800">
        <p v-if="modeler.status === 'idle'" class="text-sm text-slate-500 dark:text-slate-400">
          The verdict, the plots and the report appear here.
        </p>

        <RunProgress v-if="running" :progress="modeler.progress" @cancel="modeler.cancel()" />

        <AlertNote v-if="modeler.status === 'failed'" data-run-error>
          The run failed: {{ modeler.error }}
        </AlertNote>

        <template v-if="modeler.result !== null && accepted !== undefined">
          <VerdictBanner
            v-if="modeler.result.accepted"
            good
            :title="`Reproducible with a sample of ${count(accepted.size)} replicates`"
          >
            Two random halves of the sample agree: the EFECT error stays below
            {{ modeler.result.threshold }}. The report holds one half, a curator simulates the size
            of the sample.
            <template #facts>
              <VerdictFact label="EFECT sample size">
                <span data-fact="size">{{ count(accepted.size) }}</span>
              </VerdictFact>
              <VerdictFact label="Reported half">
                <span data-fact="half">{{ count(accepted.size / 2) }}</span>
              </VerdictFact>
              <VerdictFact label="EFECT error">
                {{ significant(accepted.mean) }} &plusmn; {{ significant(accepted.stdev, 2) }}
              </VerdictFact>
              <VerdictFact :label="`Mean + ${modeler.result.deviations} sd`">
                {{ significant(accepted.statistic) }}
              </VerdictFact>
              <VerdictFact label="Computed in">{{ seconds(modeler.result.seconds) }}</VerdictFact>
            </template>
          </VerdictBanner>
          <VerdictBanner
            v-else
            :good="false"
            :title="`Not reproducible with ${count(accepted.size)} replicates`"
          >
            The EFECT error of the largest sample is still above
            {{ modeler.result.threshold }}. Raise the largest size, or test fewer variables.
            <template #facts>
              <VerdictFact label="EFECT error">
                {{ significant(accepted.mean) }} &plusmn; {{ significant(accepted.stdev, 2) }}
              </VerdictFact>
              <VerdictFact :label="`Mean + ${modeler.result.deviations} sd`">
                {{ significant(accepted.statistic) }}
              </VerdictFact>
            </template>
          </VerdictBanner>
        </template>

        <template v-if="distribution !== null && modeler.result !== null">
          <VerdictBanner
            :good="distribution.consistent"
            :title="
              distribution.consistent
                ? `Reproducible within a tolerance of ${distribution.tolerance} with a sample of ${count(distribution.sampleSize)} replicates`
                : `The halves of the sample of ${count(distribution.sampleSize)} replicates differ`
            "
          >
            <template v-if="distribution.consistent">
              Two independent samples of this size differ by more than
              {{ distribution.tolerance }} in one of the
              {{ count(distribution.hypotheses) }} distribution functions
              <template v-if="distribution.test === 'ks'">(one per variable and time)</template>
              <template v-else>(one per direction)</template>
              with a probability of {{ distribution.alpha }} at most. The report holds the
              functions, a curator simulates a sample of the same size.
            </template>
            <template v-else>
              The first and the second half of the replicates differ more than independent
              replicates of one model do (p-value {{ pValue(distribution.halves.pValue) }}). The
              report is written, but check that the replicates are independent of each other.
            </template>
            <template #facts>
              <VerdictFact label="Sample size">
                <span data-fact="size">{{ count(distribution.sampleSize) }}</span>
              </VerdictFact>
              <VerdictFact v-if="distribution.test === 'joint'" label="Calibration replicates">
                {{ count(distribution.calibrationSize) }}
              </VerdictFact>
              <VerdictFact
                v-if="distribution.dimension !== null"
                label="Variables and times projected"
              >
                {{ count(distribution.dimension) }}
              </VerdictFact>
              <VerdictFact label="Distribution functions">
                {{ count(distribution.hypotheses) }}
              </VerdictFact>
              <VerdictFact label="Difference of the halves">
                <span data-fact="halves">{{ significant(distribution.halves.statistic) }}</span>
                ({{ pLabel(distribution.halves.pValue) }})
              </VerdictFact>
              <VerdictFact label="Computed in">{{ seconds(modeler.result.seconds) }}</VerdictFact>
            </template>
          </VerdictBanner>
        </template>

        <div
          v-if="modeler.result !== null && (accepted !== undefined || distribution !== null)"
          class="flex flex-wrap gap-3"
        >
          <ActionButton
            v-if="modeler.result.report !== null"
            data-download="report"
            primary
            @click="modeler.save('report')"
          >
            <DownloadIcon class="size-4" />
            {{ reportName }} (JSON)
          </ActionButton>
          <ActionButton
            v-if="modeler.result.test === 'efect'"
            data-download="tests"
            @click="modeler.save('tests')"
          >
            <DownloadIcon class="size-4" />
            Size tests (JSON)
          </ActionButton>
          <ActionButton data-download="sample" @click="modeler.save('sample')">
            <DownloadIcon class="size-4" />
            Sample (CSV)
          </ActionButton>
          <ActionButton v-if="modeler.result.report !== null" data-curate @click="curate()">
            Test it as a curator
            <ArrowRightIcon class="size-4" />
          </ActionButton>
        </div>

        <template v-if="distribution !== null">
          <ResultSection
            :title="`Distribution functions of the halves of the sample: ${distribution.worst.where}`"
          >
            <template #note>
              The first and the second half of the replicates where they differ most. A sample of
              independent replicates has halves which agree: the largest difference of the two
              functions, {{ significant(distribution.halves.statistic) }}, is one which chance
              explains (p-value {{ pValue(distribution.halves.pValue) }}, over all functions).
            </template>
            <EdfChart
              :series="[
                { name: 'first half', edf: distribution.worst.first },
                { name: 'second half', edf: distribution.worst.second },
              ]"
              :x-label="distribution.worst.axis"
            />
          </ResultSection>
        </template>

        <ResultSection v-if="tests.length > 0" title="EFECT error over the sample size">
          <template #note>
            The error of two random halves of the sample, sampled many times. A size is accepted
            when the mean plus its standard deviations is below the threshold; the line predicts the
            next size to test.
          </template>
          <ErrorChart
            :tests="tests"
            :power-law="powerLaw"
            :threshold="threshold"
            :deviations="deviations"
          />
        </ResultSection>

        <ResultSection v-if="tests.length > 0" title="Tests of the sample sizes">
          <TestsTable :tests="tests" :deviations="deviations" :threshold="threshold" />
        </ResultSection>

        <ResultSection v-if="modeler.result !== null" title="Throughput">
          <template #note>
            What this run computed and where its time went, measured in your browser.
          </template>
          <RunMetrics :metrics="modeler.result.metrics" />
        </ResultSection>

        <template v-if="modeler.result !== null && modeler.model !== null">
          <ResultSection title="Distribution of the variables over time">
            <template #note>
              Of the {{ count(modeler.result.summary.size) }} replicates of the sample, with its
              first {{ modeler.result.trajectoryCount }} replicates.
            </template>
            <TrajectoryGrid :view="modeler.result" :time-unit="modeler.model.info.timeUnit" />
          </ResultSection>

          <ResultSection
            v-if="distribution !== null"
            :title="
              distribution.test === 'ks'
                ? 'Empirical distribution function'
                : 'Distribution function of a projection'
            "
          >
            <template #note>
              <template v-if="distribution.test === 'ks'">
                The distribution function of a variable at a time, the share of the replicates up to
                a value, is what this test compares. The report holds one for every variable and
                time<template v-if="distribution.resolution > 0"
                  >, as {{ distribution.report.knots }} quantiles where a variable takes more
                  values</template
                >.
              </template>
              <template v-else>
                A direction weighs every variable and time, scaled by the calibration replicates.
                The projection of a replicate on it is one number, and the report holds the
                distribution function of these numbers for every direction.
              </template>
            </template>
            <EdfPanel :report="distribution.report" />
          </ResultSection>

          <ResultSection v-else title="Empirical characteristic function">
            <template #note>
              The ECF of a variable at a time is what EFECT compares. The report holds one for every
              variable and time.
            </template>
            <EcfPanel
              :variables="modeler.result.summary.variables"
              :times="modeler.result.summary.times"
              :load="modeler.ecf"
            />
          </ResultSection>
        </template>
      </div>
    </section>
  </section>
</template>
