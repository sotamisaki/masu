#!/usr/bin/env python3
"""Write THIRD_PARTY_LICENSES from the crates linked into the executable.

usage: licenses.py <output-file>
Fails if a dependency offers no licence on the allow list.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ALLOWED = {
    "MIT", "MIT-0", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC",
    "Zlib", "Unicode-3.0", "Unicode-DFS-2016", "Unlicense", "0BSD", "CC0-1.0", "BSL-1.0", "MPL-2.0",
}


def acceptable(expression: str) -> bool:
    """Whether an SPDX expression can be satisfied with allowed licences."""
    tokens = re.findall(r"\(|\)|[^\s()]+", expression.replace("/", " OR "))

    def term(i):
        if tokens[i] == "(":
            value, i = expr(i + 1)
            return value, i + 1
        name = tokens[i]
        i += 1
        if i + 1 < len(tokens) and tokens[i] == "WITH":
            name = f"{name} WITH {tokens[i + 1]}"
            i += 2
        return name in ALLOWED, i

    def conj(i):
        value, i = term(i)
        while i < len(tokens) and tokens[i] == "AND":
            other, i = term(i + 1)
            value = value and other
        return value, i

    def expr(i):
        value, i = conj(i)
        while i < len(tokens) and tokens[i] == "OR":
            other, i = conj(i + 1)
            value = value or other
        return value, i

    return expr(0)[0]


def main() -> None:
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked"], cwd=ROOT))
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    start = next(p["id"] for p in metadata["packages"] if p["name"] == "masu-cli")
    seen, queue = set(), [start]
    while queue:
        current = queue.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            # Build and dev dependencies are not distributed.
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                queue.append(dep["pkg"])

    crates = sorted((packages[i] for i in seen if packages[i]["source"]), key=lambda p: (p["name"], p["version"]))
    bad = [f'{p["name"]} {p["version"]}: {p["license"]}' for p in crates if not acceptable(p["license"] or "")]
    if bad:
        sys.exit("licences needing review:\n  " + "\n  ".join(bad))

    out = ["Masu includes the following third-party software and fonts.", "", "== Fonts ==", ""]
    out.append("Noto Sans CJK JP and Noto Serif CJK JP (SIL Open Font License 1.1)")
    out.append("Source Sans 3 (SIL Open Font License 1.1)")
    out.append("Libertinus Serif (OFL-1.1), New Computer Modern (GUST/OFL), DejaVu Sans Mono (Bitstream Vera)")
    out.append("")
    for name in ("LICENSE-NotoCJK.txt", "LICENSE-SourceSans3.md"):
        out += [f"--- {name} ---", (ROOT / "licenses" / name).read_text(encoding="utf-8").strip(), ""]

    out += ["== Citation styles and locales ==", "",
            "The CSL styles and locales embedded through hayagriva come from the Citation Style",
            "Language project (https://github.com/citation-style-language) and are licensed",
            "CC BY-SA 3.0 (https://creativecommons.org/licenses/by-sa/3.0/). Each style names its",
            "authors in its <info> element.", ""]
    out += ["== Rust crates ==", ""]
    out += [f'{p["name"]} {p["version"]} — {p["license"]} — {p.get("repository") or ""}' for p in crates]
    texts: dict[str, list[str]] = {}
    for p in crates:
        directory = Path(p["manifest_path"]).parent
        for f in sorted(directory.iterdir()):
            if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|notice)", f.name):
                text = f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
                texts.setdefault(text, []).append(f'{p["name"]} {p["version"]} ({f.name})')
    out += ["", "== Licence texts ==", ""]
    for text, users in sorted(texts.items(), key=lambda kv: kv[1]):
        out += ["-" * 72, "Applies to: " + ", ".join(users), "-" * 72, text, ""]
    Path(sys.argv[1]).write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"{len(crates)} crates, {len(texts)} distinct licence texts")


if __name__ == "__main__":
    main()
