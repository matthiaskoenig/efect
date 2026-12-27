"""Writes the references of the documentation from `docs/data/references.json`.

    python3 scripts/references_doc.py            write the page and the lists
    python3 scripts/references_doc.py --check    fail if one is stale or a citation is not

The file of the references is the one source of every entry: the authors, the year, the
title, where it appeared and its DOI, each checked against the record of the publisher.
The script writes

- the page `docs/references.md` with every entry, sorted by author and year, each with
  the anchor of its key, and
- every list between the markers `<!-- references: key ... -->` and `<!-- /references -->`
  of `dev/methods.md`, with the entries of the named keys.

A page cites an entry by a link to its anchor: `[Holm 1979](references.md#holm1979)`.
`--check` also fails on a citation of a key which does not exist, on a citation whose
text is not the label of its entry, and on an entry which no page cites.
"""

from __future__ import annotations

import json
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
DATA = DOCS / "data" / "references.json"
PAGE = DOCS / "references.md"
#: The files with lists between markers.
LISTS = [ROOT / "dev" / "methods.md"]
#: With more authors than this, the first ones and "et al." are printed.
AUTHORS = 6

CITATION = re.compile(r"\[([^\]]+)\]\(references\.md#([a-z0-9]+)\)")
MARKER = re.compile(
    r"(<!-- references:([a-z0-9 ]+)-->\n)(.*?)(<!-- /references -->)", re.DOTALL
)

HEAD = """\
# References

The publications and the software which the documentation cites. Every entry was checked
against the record of its publisher. A citation in the text, such as Holm 1979, links to its
entry here.

"""


def references() -> dict[str, dict]:
    """The entries by their key."""
    return json.loads(DATA.read_text(encoding="utf-8"))["references"]


def order(item: tuple[str, dict]) -> tuple[str, int, str]:
    """The sort key of an entry: the first author without accents, the year, the title."""
    _, entry = item
    name = unicodedata.normalize("NFKD", entry["authors"][0])
    name = "".join(c for c in name if not unicodedata.combining(c)).lower()
    return name, entry["year"], entry["title"].lower()


def text(entry: dict) -> str:
    """An entry as a line of Markdown."""
    authors = entry["authors"]
    if len(authors) > AUTHORS:
        names = ", ".join(authors[:AUTHORS]) + ", et al."
    elif len(authors) > 1:
        names = ", ".join(authors[:-1]) + " and " + authors[-1]
    else:
        names = authors[0]
    title = entry["title"].rstrip(".")
    parts = [f"{names} ({entry['year']}). "]
    if entry["type"] == "book":
        parts.append(f"*{title}*. {entry['container']}.")
    elif entry["type"] == "software":
        parts.append(f"{title}. Software.")
    else:
        where = f"*{entry['container']}*"
        if entry.get("volume"):
            where += f" {entry['volume']}"
        if entry.get("pages"):
            where += f", {entry['pages']}"
        parts.append(f"{title}. {where}.")
    if entry.get("doi"):
        parts.append(f" [doi:{entry['doi']}](https://doi.org/{entry['doi']})")
    elif entry.get("url"):
        parts.append(f" <{entry['url']}>")
    return "".join(parts)


def page(entries: dict[str, dict]) -> str:
    """The page of all entries."""
    lines = [
        f'<p id="{key}" markdown>{text(entry)}</p>\n'
        for key, entry in sorted(entries.items(), key=order)
    ]
    return HEAD + "\n".join(lines)


def filled(content: str, entries: dict[str, dict], problems: list[str]) -> str:
    """The content with every list between markers written again."""

    def block(match: re.Match[str]) -> str:
        keys = match.group(2).split()
        for key in keys:
            if key not in entries:
                problems.append(f"a list names the key {key}, which does not exist")
        chosen = {key: entries[key] for key in keys if key in entries}
        lines = [f"- {text(entry)}\n" for _, entry in sorted(chosen.items(), key=order)]
        return match.group(1) + "".join(lines) + match.group(4)

    return MARKER.sub(block, content)


def citations(entries: dict[str, dict]) -> list[str]:
    """The problems of the citations of the pages."""
    problems = []
    cited = set()
    for path in sorted(DOCS.glob("*.md")):
        if path == PAGE:
            continue
        for label, key in CITATION.findall(path.read_text(encoding="utf-8")):
            cited.add(key)
            where = path.relative_to(ROOT)
            if key not in entries:
                problems.append(f"{where}: no reference {key}")
            elif " ".join(label.split()) != entries[key]["label"]:
                problems.append(
                    f"{where}: the citation {label!r} of {key} is not "
                    f"{entries[key]['label']!r}"
                )
    problems += [
        f"no page cites the reference {key}" for key in entries if key not in cited
    ]
    return problems


def main() -> int:
    """Write or check the page and the lists."""
    check = "--check" in sys.argv[1:]
    entries = references()
    problems: list[str] = []
    targets = {PAGE: page(entries)}
    for path in LISTS:
        targets[path] = filled(path.read_text(encoding="utf-8"), entries, problems)
    for path, content in targets.items():
        current = path.read_text(encoding="utf-8") if path.exists() else ""
        if current != content:
            if check:
                problems.append(
                    f"{path.relative_to(ROOT)} is stale: run scripts/references_doc.py"
                )
            else:
                path.write_text(content, encoding="utf-8")
                print(f"wrote {path.relative_to(ROOT)}")
    problems += citations(entries)
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
