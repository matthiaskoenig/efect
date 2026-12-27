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
    <h1 class="type-title">About EFECT</h1>
    <div class="running-text type-body mt-4 space-y-3">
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

    <h2 class="type-heading mt-10">How to cite</h2>
    <p data-citation class="type-body mt-2">
      {{ PAPER_CITATION }}
      <a :href="PAPER_URL" :class="LINK" class="break-words">{{ PAPER_URL }}</a>
    </p>

    <h2 class="type-heading mt-10">How it runs</h2>
    <div class="running-text type-body mt-2 space-y-3">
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

    <h2 class="type-heading mt-10">Sources</h2>
    <ul
      data-sources
      class="type-body mt-2 list-disc space-y-1 pl-5 marker:text-slate-400 dark:marker:text-slate-600"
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

    <h2 class="type-heading mt-10">Versions</h2>
    <dl
      data-versions
      class="type-body mt-2 grid grid-cols-[auto_1fr] gap-x-8 gap-y-1 [&_dd]:font-mono [&_dd]:text-slate-900 dark:[&_dd]:text-slate-100"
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
