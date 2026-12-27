# Contributing

The layout of the repository, how the documentation is built, how a release of `efect` is made and what the continuous integration runs. The toolchain and the checks of a change are in [Install](docs/install.md); the documentation is at <https://matthiaskoenig.github.io/efect/docs/>.

## Repository

| path | content |
|---|---|
| `crates/core` | the analysis: the tests `efect`, `ks` and `joint` |
| `crates/sim` | replicates of SBML models with sbmlsim-core |
| `crates/cli` | the command line `efect` |
| `crates/python`, `python/` | the Python package |
| `crates/wasm`, `js/` | the WebAssembly module and its wrapper, the npm package `efect-core` |
| `web/` | the web application |
| `examples/` | the models of the publication, its three cases of BioModels and two models of our own, with their reports |
| `docs/`, `zensical.toml` | the documentation site |
| `dev/` | the design and the developer notes |
| `release-notes/` | the notes of the releases |
| `scripts/` | the build of the site, the studies and the generated pages, tables and figures of the documentation, the crates of `THIRD_PARTY.md`, the check of a release |

## Documentation

The documentation is built with [zensical](https://zensical.org): `uvx zensical serve` shows it while it is written, `uvx zensical build --clean --strict` builds it into `site/`. `scripts/site.sh` builds the web application and the documentation into one directory, as they are served.

Parts of the documentation are generated. Change the source and run the script; do not edit the result.

| what | written by |
|---|---|
| `docs/examples.md` | `python3 scripts/examples_doc.py` from `examples/` |
| the figures of the examples, `docs/images/examples/` | `uv run scripts/examples_figures.py --efect target/release/efect`, which simulates every example |
| the reports of the examples | `examples/reports.sh target/release/efect` |
| the tables of `docs/performance.md` and its figures, `docs/images/performance/` | `uv run scripts/performance_doc.py` from the measurements in `docs/data/performance.json` (`scripts/performance_study.py`) |
| the tables of `docs/ks.md` and `docs/validation.md` and their figures, `docs/images/methods/` | `uv run scripts/methods_doc.py` from the studies in `docs/data/scaling.json` (`scripts/scaling_study.py`) and `docs/data/validation.json` (`scripts/validation_study.py`) |
| the images of `docs/in-the-browser.md` | `web/scripts/doc-screenshots.mjs` |

`--check` of the three `*_doc.py` scripts, which the continuous integration runs, fails on a stale page or table and on a missing figure.

## Release

A release is three things, all made by one tag `vx.y.z` on a commit of `main`:

- the Python package `efect` on [PyPI](https://pypi.org/project/efect/): one abi3 wheel per platform and the source distribution,
- the JavaScript package `efect-core` on [npm](https://www.npmjs.com/package/efect-core),
- the GitHub release `efect x.y.z` with the body of `release-notes/x.y.z.md` and the command line `efect` of every platform.

The tag starts `.github/workflows/publish.yml`. The tag is the publication: a version on PyPI or npm cannot be taken back or published again, so the tag is not moved or deleted afterwards.

1. Write the release notes in `release-notes/x.y.z.md`. They become the body of the GitHub release as they are.
2. Set the version in every place which carries it:

    | Where | Checked by |
    | --- | --- |
    | `version` of `[workspace.package]` in `Cargo.toml`, and `Cargo.lock`, which `cargo check` refreshes | job `check` of `publish.yml`, against the tag; `--locked` in every build |
    | `version` in `js/package.json` | job `check` of `publish.yml`, against the tag |
    | the requirements of `efect-core` and `efect-sim` in `[workspace.dependencies]` of `Cargo.toml`, when the minor version changes (`0.1` matches every 0.1.z) | `cargo check` |
    | the version of the entry `../js` (`efect-core`) in `web/package-lock.json`, which `npm install` in `web/` refreshes | `npm ci` of the job `web` of `ci.yml` |
    | `efect.__version__` in `python/tests/test_stubs.py` | `pytest` |
    | the installation notes of `docs/install.md`, `docs/python.md` and `docs/javascript.md`, when they name a version | nothing |
    | the crates of `THIRD_PARTY.md`, when `Cargo.lock` changed: `python3 scripts/third_party.py --write` | job `rust` of `ci.yml` (`--check`) |

    The Python package has no version of its own: maturin takes the one of the workspace. The web application shows the version of `js/package.json`.

3. Make sure everything passes locally (see [the checks](docs/install.md#the-checks)), commit and push to `main`, and wait for the run of `ci.yml` to be green.
4. Run the release without publishing (see [Dry run](#dry-run)) and wait for it to be green on every platform.
5. Tag the commit on `main` and push the tag:

    ```bash
    git switch main
    git pull
    git tag vx.y.z
    git push origin vx.y.z
    ```

6. Watch the run of `publish.yml`. When a job fails for a reason outside the tree (a runner, a registry), re-run the failed jobs: a version a registry carries already is skipped, so a release can be completed. When the tree is at fault, the fix is a new version.
7. After the release, update what names the published version: the installation notes of `docs/install.md`, `docs/python.md` and `docs/javascript.md`.

### What the workflow does

| Job | What it does |
| --- | --- |
| `check` | The tagged commit is on `main`; the tag equals the version of `Cargo.toml` and of `js/package.json`; `release-notes/x.y.z.md` exists. |
| `wheel (<platform>)` | Linux x86_64 and aarch64, macOS arm64 and x86_64, Windows x86_64. Builds the abi3 wheel with maturin (the Linux ones linked with zig against glibc 2.28, `manylinux_2_28`), installs it in fresh environments of Python 3.12 and 3.15 and runs a modeler of each test on `examples/immigration_death/model.xml` (`scripts/release_smoke.py`). The wheel of Linux x86_64 also runs the tests of `python/tests`. The wheel carries `LICENSE` and `THIRD_PARTY.md`, the notices of the code it links statically. Then it builds the command line `efect` (on Linux with `cargo-zigbuild` against glibc 2.28), runs a modeler and a curator with it, and the modelers of the tests `ks` and `joint`, and packs it with `LICENSE`, `THIRD_PARTY.md` and `README.md`. |
| `sdist` | Builds the source distribution, which carries `LICENSE` and `THIRD_PARTY.md`, installs it as pip does where PyPI has no wheel, and runs the same modeler. |
| `js` | Builds `js/efect.wasm`, runs the tests of `js/`, packs the npm package, checks its files (`efect.mjs`, `efect.wasm`, `README.md`, `LICENSE`, `package.json`) and loads the installed package. The module is the analysis alone and links no solver, so the package carries no `THIRD_PARTY.md`. |
| `dist` | Collects the five wheels and the source distribution (`twine check`) and the five archives of the command line with their `SHA256SUMS`. |
| `npm` | Tag only. Publishes the package the job `js` packed, with trusted publishing and provenance. |
| `pypi` | Tag only. Publishes the files of the job `dist`, with trusted publishing and attestations, in the environment `pypi`. |
| `github_release` | Tag only, after `npm` and `pypi`. Creates the release `efect x.y.z` with the release notes and the archives of the command line. |

The registries get exactly the files which were tested, and the GitHub release is made only once both registries carry the version. The build of a wheel or of the command line needs the Rust toolchain of `rust-toolchain.toml` and a C compiler for the solvers of sbmlsim-core (on Windows the `clang` of LLVM), and no WASI SDK: the crates use the native engine of sbmlsim-core and embed no WebAssembly engine.

### Dry run

`publish.yml` runs without a tag for a branch: every job but `npm`, `pypi` and `github_release`, so everything a release publishes is built and tested on every platform and nothing is published.

```bash
gh-axi workflow run publish.yml --ref main
```

The files of the run are its artifacts `dist` (wheels and source distribution), `npm` (the package) and `cli` (the command line), kept for 7 days.

### One-time setup

No token is stored in the repository: both registries trust the OIDC token of this workflow.

- **PyPI.** A [trusted publisher](https://docs.pypi.org/trusted-publishers/) for the project `efect`: owner `matthiaskoenig`, repository `efect`, workflow `publish.yml`, environment `pypi`. For the first release it is a pending publisher, which creates the project with its first upload. The environment `pypi` exists in the settings of the repository; it holds no secret and may get required reviewers, which then approve every publication to PyPI.
- **npm.** A [trusted publisher](https://docs.npmjs.com/trusted-publishers) can only be set for a package which exists, so the version 0.1.0 of `efect-core` was published by hand (without its README, which the package carries from the next version on). The first release of all packages is therefore 0.1.1; the job `npm` of a release finds a version which is on npm already and publishes nothing. Before that release, set the trusted publisher in the settings of the package on npmjs.com: GitHub Actions, user `matthiaskoenig`, repository `efect`, workflow `publish.yml`, no environment. The workflow then publishes the package, with provenance. Without the trusted publisher the job `npm` fails and no GitHub release is made; once it is set, re-run the failed jobs.

    A version is published by hand, should it be needed again, from the commit which is tagged:

    ```bash
    node js/build.mjs
    cd js
    npm test
    npm pack --dry-run   # efect.mjs, efect.wasm, README.md, LICENSE, package.json
    npm publish --access public
    ```

## Continuous integration

`.github/workflows/ci.yml` runs on every pull request and every push to `main`, and a push to `main` deploys the site.

| Job | What it runs |
| --- | --- |
| `rust` | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the crates of `THIRD_PARTY.md` are the ones of `Cargo.lock` (`scripts/third_party.py --check`) |
| `python` | `ruff check`, `ruff format --check` and `pytest` against the package built in place |
| `js` | the build of `js/efect.wasm` and the tests of `js/` |
| `docs` | the page of the examples is the one `scripts/examples_doc.py` writes and the tables of the performance page the ones `scripts/performance_doc.py` writes, the tables of the pages on the tests the ones `scripts/methods_doc.py` writes, every figure of these pages exists, and the strict build of the documentation |
| `web` | lint, type check, unit tests and the end-to-end tests of the web application |
| `site`, `deploy` | the web application and the documentation in one directory, deployed to GitHub Pages for a push to `main` |
