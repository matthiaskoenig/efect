import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";

import AboutPage from "./pages/AboutPage.vue";
import CuratorPage from "./pages/CuratorPage.vue";
import ModelerPage from "./pages/ModelerPage.vue";

// Hash history, because a static host answers a deep link to a history-mode route with its
// own 404. The ?example= parameter sits before the hash, so a shared link to an example keeps
// working.
const routes: RouteRecordRaw[] = [
  { path: "/", name: "modeler", component: ModelerPage },
  { path: "/curator", name: "curator", component: CuratorPage },
  { path: "/about", name: "about", component: AboutPage },
  { path: "/:pathMatch(.*)*", redirect: { name: "modeler", params: {} } },
];

export const router = createRouter({
  history: createWebHashHistory(),
  routes,
  scrollBehavior: () => ({ top: 0 }),
});
