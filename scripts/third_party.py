"""The licenses of the third-party crates which the distributed builds contain.

    python3 scripts/third_party.py              print the table
    python3 scripts/third_party.py --write      write it into THIRD_PARTY.md
    python3 scripts/third_party.py --check      fail when THIRD_PARTY.md differs (CI)

The wheel links the python extension (`crates/python`), the archives of the command line
`crates/cli`, and the npm package carries `efect.wasm` (`crates/wasm`). The crates of each
come from `cargo tree` over `Cargo.lock`, without build dependencies and procedural macros,
which generate code at build time and are not compiled into a build, and without the crates
of this repository. The crates of sbmlsim-core are a git dependency and are listed.

The C libraries and the data which are no crates (SUNDIALS, AMD and the others which the
native engine of sbmlsim-core contains) are in the text of THIRD_PARTY.md, which is written
by hand.
"""

import argparse
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NOTICES = ROOT / "THIRD_PARTY.md"
BEGIN = "<!-- third-party crates: written by scripts/third_party.py, do not edit -->"
END = "<!-- end of the third-party crates -->"

#: What is distributed, and the `cargo tree` of the crate it is built from.
BUILDS = {
    "wheel": ["-p", "efect-python", "--target", "all"],
    "command line": ["-p", "efect-cli", "--target", "all"],
    "npm": ["-p", "efect-wasm", "--target", "wasm32-unknown-unknown"],
}

LINE = re.compile(
    r"^(?P<name>\S+) v(?P<version>\S+)(?: \((?P<source>[^)]*)\))?\t(?P<license>.*)$"
)


def crates(arguments: list[str]) -> set[tuple[str, str, str]]:
    """The third-party crates of a `cargo tree`: name, version and license."""
    command = [
        "cargo",
        "tree",
        "--locked",
        "-e",
        "normal,no-proc-macro",
        "--prefix",
        "none",
        "--format",
        "{p}\t{l}",
        *arguments,
    ]
    output = subprocess.run(
        command, cwd=ROOT, check=True, capture_output=True, text=True
    ).stdout
    found = set()
    for line in output.splitlines():
        match = LINE.match(line.removesuffix(" (*)"))
        if match is None:
            continue
        source = match["source"] or ""
        # a path dependency is a crate of this repository; a git dependency is third-party
        if source.startswith("/") or (len(source) > 1 and source[1] == ":"):
            continue
        name = match["name"]
        if source.startswith("http"):
            name = f"{name} (git)"
        found.add((name, match["version"], match["license"] or "unknown"))
    return found


def table() -> str:
    """The markdown table: every license with its crates and the builds which contain them."""
    found = {build: crates(arguments) for build, arguments in BUILDS.items()}
    by_license: dict[str, dict[str, list[str]]] = defaultdict(lambda: defaultdict(list))
    for crate in sorted(
        set().union(*found.values()), key=lambda c: (c[0].lower(), c[1])
    ):
        name, version, license = crate
        ships = ", ".join(build for build in BUILDS if crate in found[build])
        by_license[license][ships].append(f"{name} {version}")
    lines = ["| License | In | Crates |", "| --- | --- | --- |"]
    for license in sorted(
        by_license, key=lambda name: (-sum(map(len, by_license[name].values())), name)
    ):
        for ships in sorted(by_license[license], key=lambda s: (-len(s), s)):
            names = ", ".join(by_license[license][ships])
            lines.append(f"| {license} | {ships} | {names} |")
    return "\n".join(lines)


def main() -> int:
    """Prints, writes or checks the table."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--write", action="store_true", help="write the table into THIRD_PARTY.md"
    )
    mode.add_argument(
        "--check", action="store_true", help="fail when THIRD_PARTY.md differs"
    )
    arguments = parser.parse_args()
    generated = table()
    if not (arguments.write or arguments.check):
        print(generated)
        return 0
    text = NOTICES.read_text()
    start, stop = text.index(BEGIN) + len(BEGIN), text.index(END)
    written = f"{text[:start]}\n{generated}\n{text[stop:]}"
    if arguments.write:
        NOTICES.write_text(written)
        return 0
    if written != text:
        print(
            "THIRD_PARTY.md: the table of the third-party crates is not the one of "
            "Cargo.lock; run python3 scripts/third_party.py --write",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
