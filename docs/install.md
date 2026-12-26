# Install

## Nothing to install: the web application

<https://matthiaskoenig.github.io/efect/> runs the modeler and the curator in a browser, see
[The web application](in-the-browser.md). It needs a current browser (WebAssembly with its
fixed width vectors: Chrome 91, Firefox 89, Safari 16.4 or newer) and no account.

## From the repository

`efect` is not released yet: there is no package on crates.io, PyPI or npm. Everything is
built from the repository, which needs

- the Rust toolchain ([rustup](https://rustup.rs); the repository pins its version in
  `rust-toolchain.toml`),
- the [WASI SDK](https://github.com/WebAssembly/wasi-sdk/releases) with `WASI_SDK_PATH` set to
  it, with which sbmlsim-core builds its simulation engine,
- for the JavaScript module and the web application, Node 24.

```bash
git clone https://github.com/matthiaskoenig/efect.git
cd efect
export WASI_SDK_PATH=$HOME/opt/wasi-sdk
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

`js/` is then the npm package `efect-core`: `efect.mjs` and `efect.wasm`. See
[JavaScript](javascript.md).

### The web application

```bash
node js/build.mjs
cd web && npm install && npm run dev
```

See [the notes on its development](web.md).

## The checks

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
node js/build.mjs && (cd js && npm test)
pytest
```
