# Install

This page lists what to install for each way to run EFECT, and how to build everything from
the repository.

| Interface | Install |
| --- | --- |
| [Web application](in-the-browser.md) | nothing: open <https://matthiaskoenig.github.io/efect/> |
| [Command line](cli.md) | the binary of your platform from the [releases](https://github.com/matthiaskoenig/efect/releases) |
| [Python](python.md) | `pip install efect` |
| [JavaScript](javascript.md) | `npm install efect-core` |

The web application needs a current browser (Chrome 91, Firefox 89, Safari 16.4 or newer) and
no account.

The command line is a single binary. The releases hold one archive per platform, with their
`SHA256SUMS`.

[efect on PyPI](https://pypi.org/project/efect/) needs Python 3.12 or newer. It has a wheel
for Linux (x86_64 and aarch64), macOS (arm64 and x86_64) and Windows (x86_64), and the
source distribution.

[efect-core on npm](https://www.npmjs.com/package/efect-core) is the analysis as a
WebAssembly module.

## From the repository

The build needs

- the Rust toolchain ([rustup](https://rustup.rs) installs the version which
  `rust-toolchain.toml` pins),
- a C compiler for the solvers of the simulation engine (on Windows the `clang` of
  [LLVM](https://releases.llvm.org/) on the path; the `cl` of MSVC cannot compile them),
- [uv](https://docs.astral.sh/uv/) for the Python package,
- Node 24 for the JavaScript module and the web application.

```bash
git clone https://github.com/matthiaskoenig/efect.git
cd efect
```

### The command line

```bash
cargo build --release -p efect-cli
target/release/efect --help
```

`cargo install --path crates/cli` puts `efect` on the path instead.

### The Python package

```bash
uv sync
uv run python -c "import efect; print(efect.__version__)"
```

`uv sync` builds the package with [maturin](https://www.maturin.rs) and installs it with
numpy and the tools of the checks in `.venv`.

### The JavaScript module

```bash
node js/build.mjs        # builds js/efect.wasm
cd js && npm test
```

`js/` is then the npm package `efect-core`.

### Web application

```bash
node js/build.mjs
cd web && npm install && npm run dev
```

See [the notes on its development](https://github.com/matthiaskoenig/efect/blob/main/dev/web.md).

## The checks

The continuous integration runs these checks on every change:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
uv run ruff check && uv run ruff format --check
uv run pytest
node js/build.mjs && (cd js && npm test)
```

## License

`efect` has the MIT license. The wheels and the command line link the simulation engine of
sbmlsim-core statically, with SUNDIALS and a port of AMD of SuiteSparse (BSD-3-Clause).
[THIRD_PARTY.md](https://github.com/matthiaskoenig/efect/blob/main/THIRD_PARTY.md) has the
notices and license texts of the third-party code; the wheels, the source distribution and
the archives of the command line carry it. The npm package `efect-core` is the analysis
alone and contains none of it.

[CONTRIBUTING.md](https://github.com/matthiaskoenig/efect/blob/main/CONTRIBUTING.md)
describes the repository, the generated parts of the documentation and a release.
