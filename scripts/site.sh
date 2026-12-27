#!/usr/bin/env bash
# Builds the site of GitHub Pages into one directory: the web application at its root and
# the documentation under docs/, as they are served at
# https://matthiaskoenig.github.io/efect/ and https://matthiaskoenig.github.io/efect/docs/.
#
#     scripts/site.sh [directory]        (default: pages/)
#
# The content of the directory is what the branch gh-pages holds. It needs the Rust
# toolchain (for js/efect.wasm), `npm install` in web/ and zensical
# (`pip install zensical`, or ZENSICAL=path/to/zensical).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$(mkdir -p "${1:-$root/pages}" && cd "${1:-$root/pages}" && pwd)"
zensical="${ZENSICAL:-zensical}"

cd "$root"
node js/build.mjs
(cd web && npm run build)
python3 scripts/examples_doc.py --check
python3 scripts/performance_doc.py --check
python3 scripts/methods_doc.py --check
"$zensical" build --clean --strict

# the directory holds the site and nothing of a build before
find "$out" -mindepth 1 -maxdepth 1 ! -name .git -exec rm -rf {} +
cp -R web/dist/. "$out/"
mkdir "$out/docs"
cp -R site/. "$out/docs/"
# the files are served as they are, without the Jekyll of GitHub Pages
touch "$out/.nojekyll"
echo "$out: the web application, and the documentation under docs/"
