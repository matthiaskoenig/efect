/** Where the page and the packages it ships with are developed. */
export const REPOSITORY_URL = "https://github.com/matthiaskoenig/efect";

/** The lab the work comes out of. */
export const LAB_URL = "https://livermetabolism.com";

/** The publication of EFECT. */
export const PAPER_URL = "https://doi.org/10.1038/s44260-026-00094-y";

/** The citation of the publication of EFECT. */
export const PAPER_CITATION =
  "Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and reproducible stochastic simulations across disciplines. npj Complex (2026).";

/** The repository of the publication: the original code of EFECT and its test cases. */
export const PAPER_REPOSITORY_URL = "https://github.com/tjsego/ssr_project_2024";

/** libSSR, the library of the publication and the reference implementation of EFECT. */
export const LIBSSR_URL = "https://github.com/tjsego/libSSR";

/**
 * The documentation, which is served beside the page: the method, the tools and how to use
 * this application.
 */
export const DOCS_URL = `${import.meta.env.BASE_URL}docs/`;

/** The simulation engine of the page. */
export const SBMLSIM_CORE_URL = "https://github.com/matthiaskoenig/sbmlsim-core";

/** The version of the efect package the page ships with, read from its `package.json`. */
export const APP_VERSION: string = __APP_VERSION__;

/**
 * The commit the page was built from, from `VITE_COMMIT` or the head of the repository. Empty
 * when the build knows neither.
 */
export const APP_COMMIT: string = __APP_COMMIT__;

/** The version of sbmlsim-core this build bundles, which simulates the replicates. */
export const SBMLSIM_CORE_VERSION: string = __SBMLSIM_CORE_VERSION__;

/** The repository page for a commit. */
export const COMMIT_URL = (commit: string): string => `${REPOSITORY_URL}/commit/${commit}`;
