# Install

## Nothing to install: the web application

<https://matthiaskoenig.github.io/efect/> runs the modeler and the curator in a browser, see
[The web application](in-the-browser.md). It needs a current browser (WebAssembly with its
fixed width vectors: Chrome 91, Firefox 89, Safari 16.4 or newer) and no account.

## The packages

```bash
pip install efect          # the Python package, Python 3.12 or newer
npm install efect-core     # the JavaScript module
```

[efect on PyPI](https://pypi.org/project/efect/) has one wheel per platform (Linux x86_64 and
aarch64, macOS arm64 and x86_64, Windows x86_64) and the source distribution; see
[Python](python.md). [efect-core on npm](https://www.npmjs.com/package/efect-core) is the
analysis as a WebAssembly module; see [JavaScript](javascript.md).

The command line is a single binary per platform in the archives of the
[releases](https://github.com/matthiaskoenig/efect/releases) of the repository, with their
`SHA256SUMS`; see [Command line](cli.md).

The schedule `pilot` and the tests `ks` and `joint` ([The three tests](methods.md)) are part
of the version 0.2.0 and newer; the version 0.1.1 has the test `efect` with the schedule
`doubling`.

## From the repository

A developer builds everything from the repository, which needs

- the Rust toolchain ([rustup](https://rustup.rs); the repository pins its version in
  `rust-toolchain.toml`),
- a C compiler, which compiles the solvers of the simulation engine of sbmlsim-core (on
  Windows the `clang` of [LLVM](https://releases.llvm.org/) on the path; the `cl` of MSVC
  cannot compile them),
- for the JavaScript module and the web application, Node 24.

```bash
git clone https://github.com/matthiaskoenig/efect.git
cd efect
```

### The command line

```bash
cargo build --release -p efect-cli
target/release/efect --help
```

or `cargo install --path crates/cli`, which puts `efect` on the path. See
[Command line](cli.md).

### The Python package

The package is built with [maturin](https://www.maturin.rs) for Python 3.12 or newer; numpy
is its only dependency.

```bash
uv venv --python 3.12 .venv && source .venv/bin/activate
uv pip install maturin numpy
maturin develop --release
python -c "import efect; print(efect.__version__)"
```

See [Python](python.md).

### The JavaScript module

```bash
node js/build.mjs        # builds js/efect.wasm
cd js && npm test
```

`js/` is then the npm package `efect-core`: `efect.mjs`, `efect.wasm` and its `README.md`. See
[JavaScript](javascript.md).

### The web application

```bash
node js/build.mjs
cd web && npm install && npm run dev
```

See [the notes on its development](https://github.com/matthiaskoenig/efect/blob/main/dev/web.md).

## The checks

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
node js/build.mjs && (cd js && npm test)
pytest
```
