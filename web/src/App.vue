<script setup lang="ts">
import { RouterLink, RouterView } from "vue-router";

import AppFooter from "./components/AppFooter.vue";
import AppLogo from "./components/AppLogo.vue";
import ThemeToggle from "./components/ThemeToggle.vue";
import { DOCS_URL } from "./build";

const TABS = [
  { name: "modeler", label: "Modeler" },
  { name: "curator", label: "Curator" },
  { name: "about", label: "About" },
];
</script>

<template>
  <div
    class="flex min-h-full flex-col bg-white text-slate-900 dark:bg-slate-950 dark:text-slate-100"
  >
    <header class="border-b border-slate-200 dark:border-slate-800">
      <div class="mx-auto flex max-w-5xl flex-wrap items-center gap-x-4 px-6">
        <RouterLink
          :to="{ name: 'modeler' }"
          class="flex items-center gap-2.5 py-3 text-lg font-semibold tracking-tight text-brand-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500 dark:text-brand-300"
        >
          <AppLogo class="size-7 shrink-0" />
          EFECT
        </RouterLink>
        <p class="hidden flex-1 text-sm text-slate-500 lg:block dark:text-slate-400">
          reproducible stochastic simulations, tested in your browser
        </p>
        <div class="ml-auto flex items-center py-3 sm:order-last sm:ml-0">
          <ThemeToggle />
        </div>
        <nav
          aria-label="Sections"
          class="-mb-px flex w-full gap-1 sm:ml-auto sm:w-auto sm:self-stretch"
        >
          <RouterLink
            v-for="tab in TABS"
            :key="tab.name"
            :to="{ name: tab.name }"
            :data-tab="tab.name"
            class="flex items-center border-b-2 border-transparent px-3 py-2.5 text-sm font-medium text-slate-600 hover:text-brand-700 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-brand-500 dark:text-slate-300 dark:hover:text-brand-300"
            exact-active-class="!border-brand-600 !text-brand-700 dark:!border-brand-300 dark:!text-brand-300"
          >
            {{ tab.label }}
          </RouterLink>
          <!-- the documentation is a site of its own, served beside the page -->
          <a
            :href="DOCS_URL"
            data-tab="docs"
            class="flex items-center border-b-2 border-transparent px-3 py-2.5 text-sm font-medium text-slate-600 hover:text-brand-700 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-brand-500 dark:text-slate-300 dark:hover:text-brand-300"
          >
            Docs
          </a>
        </nav>
      </div>
    </header>

    <!-- The pages are kept alive: a run goes on, and its results stay, while a reader looks
         at another tab. -->
    <main class="flex-1">
      <RouterView v-slot="{ Component }">
        <KeepAlive><component :is="Component" /></KeepAlive>
      </RouterView>
    </main>

    <AppFooter />
  </div>
</template>
