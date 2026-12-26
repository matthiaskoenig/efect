<script setup lang="ts">
import {
  APP_COMMIT,
  APP_VERSION,
  COMMIT_URL,
  DOCS_URL,
  LIBSSR_URL,
  PAPER_CITATION,
  PAPER_REPOSITORY_URL,
  PAPER_URL,
  REPOSITORY_URL,
  SBMLSIM_CORE_URL,
  SBMLSIM_CORE_VERSION,
} from "../build";

const LINK = "text-brand-700 hover:underline dark:text-brand-300";
</script>

<template>
  <section class="mx-auto max-w-5xl px-6 py-12">
    <h1 class="text-3xl font-semibold tracking-tight text-slate-900 dark:text-slate-100">
      About EFECT
    </h1>
    <div class="running-text mt-4 max-w-prose space-y-4 text-slate-600 dark:text-slate-300">
      <p>
        EFECT, the Empirical characteristic Function Equality Convergence Test, measures whether the
        results of a stochastic simulation are reproducible. The EFECT error is the largest distance
        between the empirical characteristic functions of two samples, over every variable and time;
        a sample is reproducible when the error of its two random halves, mean plus three standard
        deviations, stays below 0.075. A modeler publishes the characteristic functions of such a
        sample as an EFECT report, and a curator tests whether an independent sample of twice that
        size reproduces it.
      </p>
      <p>
        The
        <a data-link="docs" :href="DOCS_URL" :class="LINK">documentation</a>
        explains the method with its formulas, shows how to use this application step by step and
        describes the command line tool, the Python package and the JavaScript module.
      </p>
    </div>

    <h2 class="mt-10 text-lg font-semibold text-slate-900 dark:text-slate-100">How to cite</h2>
    <p data-citation class="mt-2 max-w-prose text-sm text-slate-600 dark:text-slate-300">
      {{ PAPER_CITATION }}
      <a :href="PAPER_URL" :class="LINK" class="break-words">{{ PAPER_URL }}</a>
    </p>

    <h2 class="mt-10 text-lg font-semibold text-slate-900 dark:text-slate-100">How it runs</h2>
    <div class="running-text mt-2 max-w-prose space-y-3 text-sm text-slate-600 dark:text-slate-300">
      <p>
        The page has no server. The replicates are simulated by
        <a :href="SBMLSIM_CORE_URL" :class="LINK">sbmlsim-core</a>, which compiles the SBML model to
        WebAssembly and runs it in a pool of workers: with the stochastic simulation algorithm of
        Gillespie, or with differential equations whose initial values draw from the distributions
        of the model. The analysis is the efect library, compiled to WebAssembly from the Rust code
        of the command line tool and the Python package.
      </p>
      <p>
        A replicate depends on the seed and on its number alone, so a run gives the same report on
        every machine, whatever the number of workers. The reports are the JSON of
        <a :href="LIBSSR_URL" :class="LINK">libSSR</a>, the reference implementation of EFECT.
      </p>
    </div>

    <h2 class="mt-10 text-lg font-semibold text-slate-900 dark:text-slate-100">Sources</h2>
    <ul
      data-sources
      class="mt-2 max-w-prose list-disc space-y-1.5 pl-5 text-sm text-slate-600 marker:text-slate-400 dark:text-slate-300 dark:marker:text-slate-600"
    >
      <li>
        <a :href="DOCS_URL" :class="LINK">Documentation</a>: the method, this application and the
        tools.
      </li>
      <li>
        <a :href="REPOSITORY_URL" :class="LINK">matthiaskoenig/efect</a>: this application, the
        command line tool, the Python package and the JavaScript module (MIT).
      </li>
      <li>
        <a :href="PAPER_REPOSITORY_URL" :class="LINK">tjsego/ssr_project_2024</a>: the repository of
        the publication, with the original code of EFECT and its test cases, which the examples of
        this page are taken from.
      </li>
      <li>
        <a :href="LIBSSR_URL" :class="LINK">tjsego/libSSR</a>: the library of the publication, whose
        reports this page reads and writes.
      </li>
      <li>
        <a :href="SBMLSIM_CORE_URL" :class="LINK">matthiaskoenig/sbmlsim-core</a>: the simulation
        engine.
      </li>
    </ul>

    <h2 class="mt-10 text-lg font-semibold text-slate-900 dark:text-slate-100">Versions</h2>
    <dl
      data-versions
      class="mt-3 grid max-w-md grid-cols-[auto_1fr] gap-x-8 gap-y-1.5 text-sm text-slate-600 dark:text-slate-300 [&_dd]:font-mono [&_dd]:text-slate-900 dark:[&_dd]:text-slate-100"
    >
      <dt>efect</dt>
      <dd>
        {{ APP_VERSION
        }}<template v-if="APP_COMMIT !== ''">
          (<a :href="COMMIT_URL(APP_COMMIT)" :class="LINK">{{ APP_COMMIT.slice(0, 7) }}</a
          >)</template
        >
      </dd>
      <dt>sbmlsim-core</dt>
      <dd>{{ SBMLSIM_CORE_VERSION }}</dd>
    </dl>
  </section>
</template>
