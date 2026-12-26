#!/usr/bin/env python3
"""Check typesetting rules on the finished PDF, which unit tests cannot see.

usage: layout-check.py <masu executable> [check...]

The checks run side by side; set MASU_JOBS to choose how many processes. The
report is in the same order however many there are. Name checks to run only
those.

Needs `pypdfium2`. The checks:
- equations, figures and table notes stay with what they belong to;
- tall tables, listings and derivations: nothing leaves the page;
- spacing: headings, equations and the blocks under headings;
- headers of crowded tables: no letter is set over another;
- tables pushed down a page line by line: no row may vanish or be left alone;
- two-column documents of growing length: balancing keeps the page count;
- Japanese text at varying offsets: no line starts or ends where it must not;
- headings: the highest level used looks like a first level, and the further
  lines of a wrapped heading start under its first letter;
- two columns: a wide diagram spans both;
- tables of long names: nothing leaves the text block and no text is lost;
- titles: broken between phrases, and taken only from a heading that opens;
- author lines: an affiliation mark never leaves its name;
- code in notes and tables: never under 7pt;
- listings: shell code copied out of the PDF is what was written and parses;
- faces: `academic` is serif throughout, other themes and chosen fonts stay;
- the type scale: title and six heading levels, captions, notes, emphasis dots;
- endings, long explanations and reference lists: not cut off awkwardly;
- diagrams: labels of 7.5pt or more, no line through one, a warning otherwise;
- every example: nothing off the paper, no heading alone at the foot of a
  column, bookmarks that lead somewhere (last page fill is printed too).
"""
import contextlib
import ctypes
import io
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import traceback
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import pypdfium2 as pdfium

from jobs import jobs

MASU = str(Path(sys.argv[1]).resolve())
# The least size of a label, and how far under it still counts: as in compile.rs.
MIN_PT = 7.5 - 0.005
# Code in notes and tables has a lower floor of its own.
MIN_CODE_PT = 7.0 - 0.005
NO_START = set("、。，．）」』】〕〉》！？ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮー々・：；")
NO_END = set("（「『【〔〈《")
problems = []
# Which share of a long loop this process takes: (number, of how many).
share = (0, 1)


def mine(items):
    number, of = share
    return list(items)[number::of]


def build(work, markdown, *options, expected=None):
    """The PDF of `markdown`; any warning but `expected` stops the check."""
    (work / "a.md").write_text(markdown, encoding="utf-8")
    run = subprocess.run(
        [MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest", *options],
        cwd=work, capture_output=True, text=True,
    )
    if run.returncode or "warning" in run.stderr.replace(f"warning[{expected}]", ""):
        sys.exit(run.stderr)
    return pdfium.PdfDocument((work / "a.pdf").read_bytes())


def tables(work):
    for columns in (1, 2):
        for rows in (3, 14, 40):
            for offset in mine(range(20, 56)):
                markdown = (
                    f"---\ncolumns: {columns}\n---\n\n" + "x\\\n" * offset + "x\n\n"
                    "| No. | Item |\n|--:|:--|\n"
                    + "".join(f"| {i} | row{i} |\n" for i in range(rows))
                    + "\nTable: Caption {#tbl:a}\n"
                )
                parts = []
                for page in build(work, markdown):
                    text = page.get_textpage()
                    content = text.get_text_range()
                    lefts = [round(text.get_charbox(m.start())[0]) for m in re.finditer(r"row\d", content)]
                    parts += [lefts.count(x) for x in sorted(set(lefts))]
                case = f"table: {rows} rows, {columns} columns, offset {offset}: {parts}"
                if sum(parts) != rows:
                    problems.append(f"rows lost, {case}")
                elif len(parts) > 1 and (rows <= 12 or min(parts) < 2):
                    problems.append(f"bad break, {case}")


def pages_of(document):
    return [re.sub(r"\s+", "", page.get_textpage().get_text_range()) for page in document]


def keeping(work):
    (work / "f.svg").write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="120"><rect width="300" height="120" fill="none" stroke="#888"/></svg>'
    )
    for offset in mine(range(20, 56)):
        filler = "x\\\n" * offset + "x\n\n"
        pages = pages_of(build(work, filler + "$$ a = b $$\n\nwhere zqxafter is the value.\n"))
        if not any("zqxafter" in p and "=" in p for p in pages):
            problems.append(f"equation parted from its explanation at offset {offset}")
        pages = pages_of(build(work, filler + "$$ a = b $$\n\n$$ c = d $$\n\nHere $n$ is zqxrun.\n"))
        if not any("zqxrun" in p and p.count("=") >= 2 for p in pages):
            problems.append(f"derivation parted from its explanation at offset {offset}")
        pages = pages_of(build(work, filler + "zqxlead\\\nis given by\n\n$$ a = b $$\n"))
        if not any("zqxlead" in p and "=" in p for p in pages):
            problems.append(f"equation parted from the text that introduces it at offset {offset}")
        pages = pages_of(build(work, filler + "zqxintro, see @fig:a.\n\n![A](f.svg){#fig:a}\n\nTail.\n"))
        if not any("zqxintro" in p and "Figure1:" in p.replace(".", ":") for p in pages):
            problems.append(f"figure parted from the text that introduces it at offset {offset}")
        rows = "".join(f"| {i}[^n] | b |\n" for i in range(16))
        pages = pages_of(build(work, f"{filler}| A | B |\n|--|--|\n{rows}\n[^n]: zqxnote.\n"))
        if sum(p.count("zqxnote") for p in pages) != 1:
            problems.append(f"table note missing or repeated at offset {offset}")
        elif not any("zqxnote" in p and "15" in p for p in pages):
            problems.append(f"table note parted from the last row at offset {offset}")


def pages_of_marks(document):
    """The bookmarks that point to a page their heading is not on."""
    return [
        mark.get_title()
        for mark in document.get_toc()
        if mark.get_title().replace(" ", "")
        not in pages_of([document[mark.get_dest().get_index()]])[0]
    ]


def pagination(work):
    """Endings, long explanations and reference lists break where they read well."""
    long = "where zqxexplain is the value, " + "and the account of it goes on at length " * 6 + "to the end."
    for offset in mine(range(20, 56)):
        # The filler ends in its own paragraph: one that runs into an equation
        # is held to it, and a page of it cannot move.
        pages = pages_of(build(work, "x\\\n" * offset + f"x\n\nLead.\n\n$$ a = b $$\n\n{long}\n"))
        if not any("zqxexplain" in p and "=" in p for p in pages):
            problems.append(f"equation parted from the start of a long explanation at offset {offset}")

    if share[0]:
        return

    # A derivation taller than a page goes on over the next, every line of it.
    rows = " \\\\\n".join(f"a &= {n}" for n in range(1000, 1090))
    document = build(work, f"Start.\n\n$$\n\\begin{{aligned}}\n{rows}\n\\end{{aligned}}\n$$\n\nEnd.\n")
    # Only what is on the paper counts: text beyond its edge is still in the file.
    pages = [
        re.sub(r"\s+", "", page.get_textpage().get_text_bounded(0, 0, *page.get_size())) for page in document
    ]
    if not all(any(str(n) in page for page in pages) for n in range(1000, 1090)):
        problems.append("a long derivation runs off the page")

    sentence = "Reproducible typesetting depends on every input being named and local. "
    items = "".join(f"{i}. zqitem{i} compare the two files line by line.\n" for i in range(1, 7))
    for columns in (1, 2):
        for count in range(40, 110, 2):
            markdown = (
                f"---\ncolumns: {columns}\n---\n\n## One\n\n" + (sentence + "\n\n") * count
                + f"## Zqtail\n\nWhen they differ:\n\n{items}"
            )
            document = build(work, markdown)
            pages = pages_of(document)
            # A heading that moved over takes its bookmark with it.
            for mark in pages_of_marks(document):
                problems.append(f"a bookmark stays behind {mark}, {columns} columns, {count} paragraphs")
            # A few items left alone on the last page, under a heading that
            # would have fitted there with them.
            if len(pages) > 1 and "Zqtail" not in pages[-1] and 0 < pages[-1].count("zqitem") <= 3:
                problems.append(f"a short ending is cut off, {columns} columns, {count} paragraphs")

    (work / "r.bib").write_text("".join(
        f"@book{{k{i}, author = {{Example, Author{i}}}, title = {{Zqref{i} on keeping a list of works whole}}, "
        f"publisher = {{Example Press}}, year = {{200{i}}}}}\n" for i in range(5)
    ))
    cited = "".join(f"[@k{i}]" for i in range(5))
    for columns in (1, 2):
        for offset in range(20, 56, 2):
            markdown = (
                f"---\ncolumns: {columns}\nbibliography: r.bib\nbalance_columns: false\n---\n\n"
                + "x\\\n" * offset + f"x {cited}\n"
            )
            found = [p.count("Zqref") for p in pages_of(build(work, markdown))]
            if sorted(found)[-1] != 5:
                problems.append(f"a short reference list is split at offset {offset}: {found}")


def diagrams(work):
    """Labels of a chart stay legible, and a line never shows through one."""
    chart = (
        "flowchart LR\n  A[出力が異なる] --> B{同じ計算機でも<br/>異なるか}\n  B -- はい --> T[時刻・乱数]\n"
        "  B -- いいえ --> C{フォントが<br/>異なるか}\n  C -- はい --> F[フォント解決]\n  C -- いいえ --> D[その他]\n"
    )
    for columns in (1, 2):
        for direction in ("LR", "TD"):
            source = chart.replace("LR", direction)
            markdown = f"---\ncolumns: {columns}\nlanguage: ja\n---\n\n```mermaid\n{source}```\n\nFigure: 図。{{#fig:a}}\n"
            page = next(p for p in build(work, markdown) if "時刻" in p.get_textpage().get_text_range())
            text = page.get_textpage()
            size = printed_size(text, text.get_text_range().find("時刻"))
            if size < MIN_PT:
                problems.append(f"diagram labels print at {size:.1f}pt, {direction}, {columns} columns")
    chain = " --> ".join(f"N{i}[A rather long step number {i}]" for i in range(14))
    (work / "a.md").write_text(f"```mermaid\nflowchart LR\n  {chain}\n```\n")
    run = subprocess.run([MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True, text=True)
    if "diagram-text-too-small" not in run.stderr or "a.md:1" not in run.stderr:
        problems.append(f"an unreadable diagram is not reported: {run.stderr[:200]}")


def rendered(document, keep):
    """The first page drawn with only its text, or only its shapes."""
    page = document[0]
    for item in list(page.get_objects(max_depth=1)):
        if item.type != keep:
            page.remove_obj(item)
    page.gen_content()
    return page.render(scale=6, grayscale=True)


def darkest(bitmap, height, box):
    """The darkest pixel of a box, given in points from the foot of the page."""
    left, bottom, right, top = box
    return min(
        bitmap.buffer[y * bitmap.stride + x]
        for y in range(int((height - top) * 6), int((height - bottom) * 6) + 1)
        for x in range(int(left * 6), int(right * 6) + 1)
    )


def explanations(work):
    """A short explanation never leaves its equation; a long one may break, but
    only after it has started beside it. Both are judged at the column width.
    """
    filler = "Reproducible typesetting depends on every input being named. "
    short = "where zqfirst is the value and zqlast its bound."
    long = "where zqfirst is the value, " + "and each further clause adds to the explanation, " * 14 + "until zqlast."
    for columns in (1, 2):
        for name, explanation in (("short", short), ("long", long)):
            parted = 0
            for before in range(30, 75, 3):
                markdown = f"---\ncolumns: {columns}\n---\n\n" + f"{filler * 2}\n\n" * (before // 2) + f"$$ y = x $$ {{#eq:a}}\n\n{explanation}\n"
                places = {}
                for number, page in enumerate(build(work, markdown)):
                    text = page.get_textpage()
                    for word in ("(1)", "zqfirst", "zqlast"):
                        found = text.search(word).get_next()
                        if found:
                            left = text.get_charbox(found[0])[0]
                            places[word] = (number, columns == 2 and left > page.get_width() / 2 and word != "(1)"
                                            or columns == 2 and word == "(1)" and left > page.get_width() * 0.75)
                case = f"{name}, {columns} columns, {before} before"
                if len(places) != 3:
                    problems.append(f"an equation or its explanation is lost: {case}")
                    continue
                if places["(1)"] != places["zqfirst"]:
                    problems.append(f"an explanation left its equation: {case}")
                parted += places["zqfirst"] != places["zqlast"]
            if name == "short" and parted:
                problems.append(f"a short explanation was broken, {columns} columns")
            if name == "long" and not parted:
                problems.append(f"a long explanation was never broken, {columns} columns")


def collisions(work):
    """No line, arrowhead or frame through any letter of a diagram, no letter
    over another, none hidden, and no two shapes over one another.
    """
    branches = (
        "flowchart {d}\n  A{{出力は同じか}} -- はい --> B[完了 done]\n  A -- いいえ --> C{{Same fonts?}}\n"
        "  C -- Yes --> D[PDF を出力]\n  C -- No --> E{{2回目も v1.5?}}\n  E -- True --> B\n"
        "  E -- False --> A\n  E -. はい .-> E\n"
        "  D -->|\"とても長いラベル a rather long label 100% (x+y)\"| B\n  C -->|二行の<br/>ラベル| F[End]\n  A -- No --> F\n"
    )
    charts = {
        "LR": branches.format(d="LR"),
        "TD": branches.format(d="TD"),
        "sequence": "sequenceDiagram\n  A->>B: はい\n  B->>B: 自分で確認 check 1\n  B-->>A: いいえ No\n  A->>C: Yes, a message long enough to cross a line\n",
        "state": "stateDiagram-v2\n  [*] --> 下書き\n  下書き --> 下書き : 保存\n  下書き --> レビュー : Yes\n  レビュー --> 下書き : No\n  レビュー --> [*]\n",
    }
    for name, chart in charts.items():
        for columns in (1, 2):
            markdown = f"---\ncolumns: {columns}\nlanguage: ja\npage_numbers: false\n---\n\n```mermaid\n{chart}```\n\nFigure: f {{#fig:a}}\n"
            (work / "a.md").write_text(markdown, encoding="utf-8")
            run = subprocess.run([MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True, text=True)
            case = f"{name}, {columns} columns"
            if run.returncode:
                problems.append(f"diagram does not build, {case}: {run.stderr[:200]}")
                continue
            data = (work / "a.pdf").read_bytes()
            page = pdfium.PdfDocument(data)[0]
            height = page.get_height()
            text = page.get_textpage()
            letters = [
                (text.get_text_range(i, 1), text.get_charbox(i))
                for i in range(text.count_chars())
                if text.get_text_range(i, 1).strip()
            ]
            shapes = rendered(pdfium.PdfDocument(data), pdfium.raw.FPDF_PAGEOBJ_PATH)
            words = rendered(pdfium.PdfDocument(data), pdfium.raw.FPDF_PAGEOBJ_TEXT)
            both = page.render(scale=6, grayscale=True)
            for letter, box in letters:
                around = (box[0] - 0.4, box[1] - 0.4, box[2] + 0.4, box[3] + 0.4)
                if darkest(shapes, height, around) < 200:
                    problems.append(f"a line or frame meets {letter!r}, {case}")
                elif darkest(words, height, box) < 120 and darkest(both, height, box) > 180:
                    problems.append(f"{letter!r} is hidden, {case}")
            for n, (first, a) in enumerate(letters):
                for second, b in letters[n + 1:]:
                    across = min(a[2], b[2]) - max(a[0], b[0])
                    down = min(a[3], b[3]) - max(a[1], b[1])
                    smaller = min((a[2] - a[0]) * (a[3] - a[1]), (b[2] - b[0]) * (b[3] - b[1]))
                    if across > 0 and down > 0 and across * down > 0.25 * smaller:
                        problems.append(f"{first!r} and {second!r} are set over one another, {case}")
            # Shapes are the pale filled paths.
            frames = []
            for item in page.get_objects(filter=[pdfium.raw.FPDF_PAGEOBJ_PATH], max_depth=1):
                rgba = [ctypes.c_uint() for _ in range(4)]
                pdfium.raw.FPDFPageObj_GetFillColor(item.raw, *rgba)
                if [c.value for c in rgba[:3]] == [0xF4] * 3:
                    frames.append(item.get_bounds())
            for n, a in enumerate(frames):
                for b in frames[n + 1:]:
                    if min(a[2], b[2]) - max(a[0], b[0]) > 1 and min(a[3], b[3]) - max(a[1], b[1]) > 1:
                        problems.append(f"two shapes overlap, {case}")


def fits(work):
    """Nothing held in one piece may run off the page or lose a line."""
    cell = "Reproducible typesetting depends on every input being named. " * 9
    cases = {
        f"table of {rows} long rows, {columns} columns": f"---\ncolumns: {columns}\n---\n\n"
        "| Key | Text |\n|--|--|\n" + "".join(f"| k{i} | {cell} zq{i}end |\n" for i in range(rows))
        for rows in (3, 9, 12, 16)
        for columns in (1, 2)
    }
    long_line = "word " * 120
    cases["listing of long lines"] = "```\n" + "".join(f"{long_line} zq{i}end\n" for i in range(12)) + "```\n"
    cases["one enormous line of code"] = "```\n" + "word " * 2000 + "zq0end\n```\n"
    cases["tall derivation"] = (
        "$$ mat(" + "a; " * 30 + "a) $$\n\n" + "$$ mat(" + "b; " * 30 + "b) $$\n\n" + "where zq0end is given.\n"
    )
    for name, markdown in cases.items():
        text = ""
        for page in build(work, markdown, expected="code-line-wrapped"):
            words = page.get_textpage()
            content = words.get_text_range()
            text += content
            bottoms = [words.get_charbox(i)[1] for i, c in enumerate(content) if not c.isspace()]
            if bottoms and min(bottoms) < 20:
                problems.append(f"runs off the page: {name}")
        for marker in set(re.findall(r"zq\d+end", markdown)):
            if re.sub(r"\s+", "", text).count(marker) != 1:
                problems.append(f"{marker} lost or repeated: {name}")


def headers(work):
    """Headers of a crowded table stay inside their columns."""
    names = ["Capability", "Command line", "Rust library", "Python", "JavaScript", "Model Context Protocol server", "Notes"]
    rows = [
        ["Build a document from Markdown", "yes", "yes", "yes", "yes", "yes", "Identical output bytes on every surface for the same inputs and fonts."],
        ["Verify a manifest", "yes", "yes", "no", "no", "yes", "Reports which input changed."],
    ]
    markdown = "".join(f"| {' | '.join(cells)} |\n" for cells in (names, ["--"] * len(names), *rows))
    for theme in ("academic", "report", "minimal", "specification"):
        page = build(work, markdown, "--theme", theme)[0].get_textpage()
        content = page.get_text_range()
        letters = [(c, page.get_charbox(i)) for i, c in enumerate(content) if c.isalnum()]
        for (a, (_, low, right, _)), (b, (left, bottom, _, _)) in zip(letters, letters[1:]):
            # The next letter of the same line starts inside this one.
            if abs(bottom - low) < 4 and right - 40 < left < right - 1:
                problems.append(f"letters overlap, {theme}: {a}{b}")
                break


def balance(work):
    sentence = "Reproducible typesetting depends on every input being named and local. "
    for sections in mine(range(1, 22)):
        markdown = "---\ncolumns: 2\ntitle: T\n---\n\n" + "".join(
            f"## Section {i}\n\n{sentence * (2 + i % 3)}\n\n" for i in range(sections)
        )
        plain = build(work, markdown, "--set", "balance_columns=false")
        balanced = build(work, markdown)
        if len(plain) != len(balanced):
            problems.append(f"balancing changed the page count at {sections} sections")


def kinsoku(work):
    sentence = "行頭の「っ」「ゃ」「ー」や句読点（閉じ括弧）を避ける。コンピューターやチェックリスト、ジャッジもTypstで扱う。"
    body = "".join("あいうえお"[: i % 5] + sentence + "\n\n" for i in range(14))
    markdown = f"---\ntitle: 日本語の禁則処理を確認するための長い表題をもつ文書\nlanguage: ja\n---\n\n# 長い見出しが二行に折り返すときの禁則処理も確認する\n\n{body}"
    for theme in ("academic", "report", "minimal", "specification"):
        for page in build(work, markdown, "--theme", theme):
            for line in page.get_textpage().get_text_range().splitlines():
                line = line.strip()
                if line and (line[0] in NO_START or line[-1] in NO_END):
                    problems.append(f"kinsoku, {theme}: {line[:8]}…{line[-8:]}")


def printed_size(text, index):
    """The size a character is printed at, scaling included."""
    matrix = pdfium.raw.FS_MATRIX()
    pdfium.raw.FPDFText_GetMatrix(text, index, matrix)
    return pdfium.raw.FPDFText_GetFontSize(text, index) * math.hypot(matrix.c, matrix.d)


def boxes(page, word):
    """The box of the first letter of the first occurrence of `word`."""
    text = page.get_textpage()
    found = text.search(word).get_next()
    if found is None:
        sys.exit(f"not found on the page: {word}")
    return text.get_charbox(found[0])


def headings(work):
    """The look of a heading follows its rank, not its Markdown level."""
    heights = {}
    for source in ("#", "##"):
        markdown = f"---\ntitle: T\n---\n\n{source} Hhh\n\n{source}# Hkk\n\nbody\n"
        page = build(work, markdown)[0]
        heights[source] = [round(boxes(page, w)[3] - boxes(page, w)[1], 1) for w in ("Hhh", "Hkk")]
    if heights["#"] != heights["##"] or heights["#"][0] <= heights["#"][1]:
        problems.append(f"heading sizes follow the Markdown level: {heights}")
    long = "Hfirst " + "and more words to fill the line " * 4 + "end"
    for theme in ("academic", "report", "specification"):
        page = build(work, f"---\ntitle: T\n---\n\n# {long}\n", "--theme", theme)[0]
        text = page.get_textpage()
        content = text.get_text_range()
        start = content.index("Hfirst")
        first = text.get_charbox(start)
        below = [text.get_charbox(i) for i in range(start, len(content)) if not content[i].isspace()]
        second = [b for b in below if b[1] < first[1] - 8]
        if not second or abs(min(b[0] for b in second) - first[0]) > 1.5:
            problems.append(f"wrapped heading does not hang, {theme}")


def spacing(work):
    """`academic`: headings bind to each other and to what follows, equations
    stand apart from the text, and what opens a section stays near its heading."""
    def baselines(markdown, *words):
        page = build(work, markdown)[0]
        return [boxes(page, word)[1] for word in words]

    for offset in mine(range(20, 56)):
        for name, block in (
            ("text", "zqxbody\n"), ("a list", "- zqxbody\n"), ("an equation", "$$ a = b $$\n\nzqxbody\n"),
            ("a listing", "```\nzqxbody\n```\n"),
        ):
            pages = pages_of(build(work, "x\\\n" * offset + f"x\n\n# Hone\n\n## Htwo\n\n{block}"))
            together = [p for p in pages if "Hone" in p]
            if not together or "Htwo" not in together[0] or not ("zqxbody" in together[0] or "=" in together[0]):
                problems.append(f"headings left at the foot of a page before {name}, offset {offset}")
    if share[0]:
        return

    first, second, third, body = baselines(
        "Htext\n\n# Hone\n\n## Htwo\n\nHbody\n", "Htext", "Hone", "Htwo", "Hbody"
    )
    before, stacked, under = first - second, second - third, third - body
    if not (before > stacked > under > 0 and before > stacked * 1.3):
        problems.append(f"headings do not group: {before:.1f} above, {stacked:.1f} between, {under:.1f} below")
    text, after = baselines("# Hone\n\nHtext\n\n## Htwo\n\nHbody\n", "Htext", "Htwo")
    if not text - after > stacked + 4:
        problems.append(f"a heading after text is as close as one after a heading: {text - after:.1f}")

    top, formula, foot = baselines("Htext\n\n$$ E = M $$\n\nHbody\n", "Htext", "1)", "Hbody")
    above, below = top - formula, formula - foot
    if not (above > 17 and below > 17 and abs(above - below) < 3):
        problems.append(f"space around an equation: {above:.1f} above, {below:.1f} below")
    one, two = baselines("Htext\n\n$$ E = M $$\n\n$$ F = M $$\n\nHbody\n", "1)", "2)")
    if not 10 < one - two < above - 2:
        problems.append(f"equations of a run: {one - two:.1f} apart, {above:.1f} from the text")

    _, paragraph = baselines("# Hone\n\nHbody\n", "Hone", "Hbody")
    plain = _ - paragraph
    for name, block in (
        ("a list", "- Hbody\n"), ("a listing", "```\nHbody\n```\n"), ("a quotation", "> Hbody\n"),
        ("a note", "> [!NOTE]\n> x\n"),
    ):
        head, start = baselines(f"# Hone\n\n{block}", "Hone", "Note" if name == "a note" else "Hbody")
        # A listing has its own padding, within which its first line stands.
        if head - start > plain + (14 if name == "a listing" else 6):
            problems.append(f"{name} stands off its heading: {head - start:.1f}, text {plain:.1f}")


def spanning(work):
    """A diagram too wide for a column is set across both."""
    chain = " --> ".join(f"N{i}[Step number {i}]" for i in range(6))
    markdown = f"---\ncolumns: 2\n---\n\ntext\n\n```mermaid\nflowchart LR\n  {chain}\n```\n\nFigure: Wide. {{#fig:w}}\n"
    page = build(work, markdown)[0]
    width = page.get_width()
    if not (boxes(page, "0")[0] < width * 0.4 and boxes(page, "5")[0] > width * 0.6):
        problems.append("a wide diagram was held in one column")


def lines_of(page):
    return [l.strip() for l in page.get_textpage().get_text_range().splitlines() if l.strip()]


def inside_the_page(work):
    """Nothing is printed outside the text block, however a table is filled."""
    cells = {
        "address": "https://example.org/a/very/long/path/that/never/ends/index.html",
        "name": "`configuration_manager_factory_instance_provider`",
        "digest": "0123456789abcdef" * 4,
        "word": "Internationalization",
        "japanese": "再現性の測定結果",
    }
    for name, cell in cells.items():
        for columns, width in ((1, 4), (2, 3), (3, 3)):
            row = "|" + f" {cell} |" * width + "\n"
            (work / "a.md").write_text(f"---\ncolumns: {columns}\n---\n\n{row}|{' --- |' * width}\n{row}")
            run = subprocess.run([MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True, text=True)
            if run.returncode:
                sys.exit(run.stderr)
            if "table-too-wide" in run.stderr:
                continue
            page = pdfium.PdfDocument((work / "a.pdf").read_bytes())[0]
            text = page.get_textpage()
            boxes = [text.get_charbox(i) for i in range(text.count_chars()) if not text.get_text_range(i, 1).isspace()]
            if min(b[0] for b in boxes) < 40 or max(b[2] for b in boxes) > page.get_width() - 40:
                problems.append(f"a table of {name}s leaves the text block in {columns} columns")
            found = re.sub(r"\s", "", text.get_text_range())
            if found.count(cell.strip("`").replace("-", "")) < 2 * width and name != "word":
                problems.append(f"text of a table of {name}s is missing in {columns} columns")


def titles(work):
    """Titles break where they read best, and only a heading that opens a document is one."""
    title = "Design and Evaluation of a Deterministic Typesetting Pipeline for Reproducible Research Documents"
    lines = lines_of(build(work, f"---\ntitle: {title}\n---\n\nx\n")[0])
    expected = [
        "Design and Evaluation",
        "of a Deterministic Typesetting Pipeline",
        "for Reproducible Research Documents",
    ]
    if lines[:3] != expected:
        problems.append(f"title breaks as {lines[:3]}")
    japanese = "再現可能な文書生成における組版の設計と、長期的な保守に関する評価"
    lines = lines_of(build(work, f"---\ntitle: {japanese}\nlanguage: ja\n---\n\nx\n")[0])
    if any(l[0] in NO_START for l in lines) or "".join(lines[:-1]) != japanese:
        problems.append(f"Japanese title breaks as {lines}")

    late = lines_of(build(work, "An introduction.\n\n# Main Results\n\n## Evaluation\n")[0])
    if not any(re.match(r"1\s*Main Results", l) for l in late):
        problems.append(f"a heading after text became the title: {late}")
    jumps = lines_of(build(work, "## Intro\n\n#### Background\n\n## Method\n\n### Setup\n")[0])
    numbers = [l.split()[0] for l in jumps if l[0].isdigit() and " " in l]
    if numbers != ["1", "1.1", "2", "2.1"]:
        problems.append(f"skipped levels are numbered {numbers}")


def author_lines(work):
    """However the names wrap, a mark stays with its name."""
    for count in range(3, 14):
        authors = "".join(f"  - {{name: Person Number{i}, affiliation: Place {i % 3}}}\n" for i in range(count))
        lines = lines_of(build(work, f"---\ntitle: T\nauthors:\n{authors}---\n\nx\n")[0])
        bad = [l for l in lines if re.match(r"[\d,、]+[,、]? *Person|[,、]", l)]
        if bad:
            problems.append(f"{count} authors: a line starts with {bad[0][:20]!r}")


def small_type(work):
    """Code in notes and tables stays legible, and notes stay on their page."""
    markdown = (
        "---\ncolumns: 2\n---\n\n" + "Filler text for a page. " * 40 + "\n\n"
        "Marked.[^n]\n\n[^n]: A note with `noteword` in it.\n\n"
        "| A | B |\n|--|--|\n| `cellword` | x[^t] |\n\n[^t]: With `tableword`.\n"
    )
    page = build(work, markdown)[0]
    text = page.get_textpage()
    content = text.get_text_range()
    for word in ("noteword", "cellword", "tableword"):
        at = content.find(word)
        if at < 0:
            problems.append(f"{word} is not on the first page")
        elif printed_size(text, at + 1) < MIN_CODE_PT:
            problems.append(f"{word} is set under 7pt")


def samples(work):
    """Every example: all of it on the paper, no heading left at a column foot.

    Also prints how far down the last page is filled, and by how much its
    columns differ. Those two are for a reader to judge, not for failing on.
    """
    root = Path(__file__).resolve().parent.parent / "examples"
    print(f"{'sample':44} pages  last page  columns differ")
    for source in sorted(root.rglob("*.md")):
        name = source.relative_to(root).as_posix()
        run = subprocess.run(
            [MASU, "build", source.name, "-o", str(work / "s.pdf"), "--no-manifest"],
            cwd=source.parent, capture_output=True, text=True,
        )
        if run.returncode:
            problems.append(f"{name} does not build: {run.stderr[:200]}")
            continue
        document = pdfium.PdfDocument((work / "s.pdf").read_bytes())
        for number, page in enumerate(document):
            width, height = page.get_size()
            text = page.get_textpage()
            boxes_ = [text.get_charbox(i) for i in range(text.count_chars())]
            boxes_ = [box for box in boxes_ if box[2] > box[0]]
            if any(l < -0.5 or b < -0.5 or r > width + 0.5 or t > height + 0.5 for l, b, r, t in boxes_):
                problems.append(f"{name}: text leaves page {number + 1}")
        for mark in document.get_toc():
            target = mark.get_dest()
            if target is None or target.get_index() is None:
                problems.append(f"{name}: bookmark {mark.get_title()!r} leads nowhere")
                continue
            x, y = target.get_view()[1][:2]
            text = document[target.get_index()].get_textpage()
            below = text.get_text_bounded(left=x - 2, bottom=y - 90, right=x + 150, top=y - 22)
            if not below.strip():
                problems.append(f"{name}: nothing follows the heading {mark.get_title()!r}")

        front = re.match(r"---\n(.*?)\n---", source.read_text(encoding="utf-8"), re.S)
        found = front and re.search(r"^columns:\s*(\d)", front[1], re.M)
        columns = int(found[1]) if found else 1
        width, height = document[len(document) - 1].get_size()
        # The page number sits in the bottom margin.
        printed = [box for box in boxes_ if box[1] > 62]
        top, low = max(box[3] for box in printed), min(box[1] for box in printed)
        filled = (top - low) / (height - 2 * 70)
        difference = ""
        if columns > 1:
            feet = [
                min((b for l, b, _, _ in printed if int(l * columns / width) == column), default=top)
                for column in range(columns)
            ]
            difference = f"{max(feet) - min(feet):.0f}pt"
        print(f"{name:44} {len(document):5}  {min(filled, 1):8.0%}  {difference:>14}")


def extracted(document):
    """The text a viewer would copy, line by line, indentation aside."""
    text = "\n".join(page.get_textpage().get_text_range() for page in document)
    return [line.strip() for line in text.splitlines()]


def listings(work):
    """Shell code taken back out of the PDF is the code that was written.

    Every line of every listing in the examples has to come out whole and in
    order, and what comes out has to parse. A line too long for its column is
    reported, not wrapped in silence.
    """
    root = Path(__file__).resolve().parent.parent / "examples"
    checked = 0
    for source in sorted(root.rglob("*.md")):
        blocks = re.findall(r"^```(?:sh|bash)\n(.*?)^```$", source.read_text(encoding="utf-8"), re.M | re.S)
        if not blocks:
            continue
        name = source.relative_to(root).as_posix()
        subprocess.run(
            [MASU, "build", source.name, "-o", str(work / "l.pdf"), "--no-manifest"],
            cwd=source.parent, capture_output=True, check=True,
        )
        copied = extracted(pdfium.PdfDocument((work / "l.pdf").read_bytes()))
        for block in blocks:
            written = [line.strip() for line in block.splitlines() if line.strip()]
            start = next((i for i, line in enumerate(copied) if line == written[0]), None)
            found = [] if start is None else [line for line in copied[start:] if line][: len(written)]
            if found != written:
                problems.append(f"{name}: a listing is not copied as written: {found}")
                continue
            # Windows has no `sh` outside its own shell; the lines are compared there.
            if shutil.which("sh"):
                (work / "l.sh").write_text("\n".join(found) + "\n", encoding="utf-8")
                parsed = subprocess.run(["sh", "-n", "l.sh"], cwd=work, capture_output=True, text=True)
                if parsed.returncode:
                    problems.append(f"{name}: a copied listing does not parse: {parsed.stderr}")
            checked += 1
    if not checked:
        problems.append("listings: no example has shell code to check")

    for length, long in ((40, False), (90, True)):
        line = "echo " + "x" * (length - 5)
        (work / "a.md").write_text(f"---\ncolumns: 2\n---\n\n```sh\n{line}\n```\n", encoding="utf-8")
        run = subprocess.run(
            [MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True, text=True,
        )
        if run.returncode or ("code-line-wrapped" in run.stderr) != long:
            problems.append(f"listings: {length} characters in a column, reported: {run.stderr[:200]}")


def faces(document):
    """The names of the faces each page's text is set in, with that text."""
    found = {}
    for page in document:
        textpage = page.get_textpage()
        for item in page.get_objects(filter=[pdfium.raw.FPDF_PAGEOBJ_TEXT], max_depth=8):
            font = pdfium.raw.FPDFTextObj_GetFont(item.raw)
            length = pdfium.raw.FPDFFont_GetBaseFontName(font, None, 0)
            name = ctypes.create_string_buffer(length)
            pdfium.raw.FPDFFont_GetBaseFontName(font, name, length)
            length = pdfium.raw.FPDFTextObj_GetText(item.raw, textpage.raw, None, 0)
            text = (ctypes.c_ushort * (length // 2 + 1))()
            pdfium.raw.FPDFTextObj_GetText(item.raw, textpage.raw, text, length)
            face = name.value.decode("utf-8", "replace").split("+")[-1]
            found[face] = found.get(face, "") + bytes(text).decode("utf-16-le", "replace").rstrip("\0")
    return found


def typefaces(work):
    """`academic` is Mincho and serif throughout; fonts the author chose stay."""
    body = (
        "---\ntitle: 題名 Title 2026\nsubtitle: 副題 Subtitle\nlanguage: ja\n"
        "authors: [{name: 著者 Author, affiliation: 所属 Lab}]\nabstract: 概要の文 Abstract.\n"
        "keywords: [鍵, key]\ntoc: true\n---\n\n"
        "# 大見出し Heading\n\n## 中見出し Second\n\n### 小見出し Third\n\n"
        "本文と*強調*と**太字**と *Latin emphasis*。脚注。[^n]\n\n[^n]: 注の文 note.\n\n"
        "> [!NOTE]\n> 注記 note.\n\n> 引用 quote.\n\n| 表頭 Head | B |\n|--|--|\n| 値 | 1 |\n\nTable: 表題 Caption\n\n"
        "```mermaid\nflowchart TD\n  A[原稿 Draft] -->|はい| B[出力]\n```\n"
    )
    used = faces(build(work, body))
    sans = {name: text[:20] for name, text in used.items() if "Sans" in name and "Mono" not in name}
    if sans:
        problems.append(f"academic sets sans faces: {sans}")
    for face, words in (("NotoSerifJP-Bold", "大見出し中見出し小見出し太字"), ("LibertinusSerif-Bold", "HeadingSecondThird")):
        missing = [c for c in words if c not in used.get(face, "")]
        if missing:
            problems.append(f"not set in {face}: {''.join(missing)}")
    if "強調" not in used.get("NotoSerifJP-Regular", ""):
        problems.append("Japanese emphasis left the Mincho of the text")
    if "強調" not in "".join(pages_of(build(work, body))):
        problems.append("emphasised characters are parted in the text of the file")

    chosen = faces(build(work, "---\nlanguage: ja\nfont: Source Sans 3\ncjk_font: Noto Sans JP\n---\n\n# 見出し Heading\n\n本文 text.\n"))
    if any("Serif" in name for name in chosen):
        problems.append(f"the fonts the author chose are overridden: {sorted(chosen)}")
    report = faces(build(work, "---\nlanguage: ja\n---\n\n# 見出し Heading\n\n本文 text.\n", "--theme", "report"))
    if "NotoSansJP-Bold" not in report:
        problems.append(f"report lost its sans Japanese headings: {sorted(report)}")


def dashed_paths(document):
    """How many dashed lines are drawn: emphasis dots are drawn as one."""
    return sum(
        pdfium.raw.FPDFPageObj_GetDashCount(item.raw) > 0
        for page in document
        for item in page.get_objects(filter=[pdfium.raw.FPDF_PAGEOBJ_PATH], max_depth=8)
    )


def type_scale(work):
    """Title and six heading levels step down in size, all bold and in the
    faces of the text; captions and notes are not; nothing falls back."""
    head = "---\ntitle: 題名 Title\nlanguage: ja\n---\n\n"
    levels = "".join(f"{'#' * n} 見{n} Head{n}\n\n本文 body。\n\n" for n in range(1, 7))
    rest = (
        "文。脚注。[^n]\n\n[^n]: 注記文 footnote.\n\n| 列 | B |\n|--|--|\n| 値 | 1 |\n\nTable: 表題 caption\n\n"
        "```mermaid\nflowchart TD\n  A[原稿 Draft] --> B[出力 Output]\n```\n"
    )
    document = build(work, head + levels + rest)
    sizes = {}
    for page in document:
        text = page.get_textpage()
        content = text.get_text_range()
        for word in ["題名", "本文", "注記文", "表題", *(f"見{n}" for n in range(1, 7))]:
            at = content.find(word)
            if at >= 0 and word not in sizes:
                sizes[word] = printed_size(text, at)
    if len(sizes) != 10:
        problems.append(f"type scale: some text is missing: {sorted(sizes)}")
        return
    steps = [sizes[word] for word in ["題名", *(f"見{n}" for n in range(1, 7)), "本文"]]
    if any(a < b - 0.01 for a, b in zip(steps, steps[1:])) or not steps[0] > steps[1] > steps[2] > steps[3]:
        problems.append(f"type scale: sizes do not step down: {[round(s, 2) for s in steps]}")
    if not (sizes["注記文"] < sizes["本文"] and sizes["表題"] < sizes["本文"]):
        problems.append(f"type scale: notes or captions are not smaller than the text: {sizes}")
    used = faces(document)
    bold = used.get("NotoSerifJP-Bold", "")
    for word in ["題名", *(f"見{n}" for n in range(1, 7))]:
        if word[0] not in bold:
            problems.append(f"{word} is not set in bold Mincho")
    for word in ("本文", "注記文", "表題", "原稿"):
        if word not in used.get("NotoSerifJP-Regular", ""):
            problems.append(f"{word} is not set in the Mincho of the text")
    others = sorted(set(used) - {name for name in used if re.match(r"(NotoSerifJP|LibertinusSerif|DejaVuSansMono)", name)})
    if others:
        problems.append(f"type scale: fell back to {others}")

    plain = build(work, "---\nlanguage: ja\n---\n\n本文と強調。\n")
    dotted = build(work, "---\nlanguage: ja\n---\n\n本文と*強調*。\n")
    if dashed_paths(dotted) <= dashed_paths(plain):
        problems.append("Japanese emphasis lost its dots")


def widths(work):
    """A width the author gives is kept, and small labels are told either way."""
    chain = "flowchart LR\n " + " --> ".join(f"n{i}[step {i}]" for i in range(10))
    many = "flowchart TD\n" + "".join(f" r --> m{i}[node {i}]\n" for i in range(14))
    short = "flowchart TD\n A[first] --> B[second]"
    for columns in (1, 2, 3):
        for width, small in (("200pt", False), ("5mm", True), ("100%", False), ("2%", True)):
            source = f"---\ncolumns: {columns}\n---\n\n```mermaid {{width={width}}}\n{short}\n```\n"
            (work / "a.md").write_text(source, encoding="utf-8")
            run = subprocess.run([MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True, text=True)
            if ("diagram-text-too-small" in run.stderr) != small or run.returncode:
                problems.append(f"width {width} in {columns} columns: {run.stderr[:200]!r}")
        for chart in (chain, many):
            (work / "a.md").write_text(f"---\ncolumns: {columns}\n---\n\n```mermaid {{width=30mm}}\n{chart}\n```\n", encoding="utf-8")
            run = subprocess.run([MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True, text=True)
            if "diagram-text-too-small" not in run.stderr:
                problems.append(f"an unreadable {chart[:12]!r} at 30mm is not reported, {columns} columns")
    # Twice the width, twice the letters: the width asked for is the one drawn.
    sizes = []
    for width in ("120pt", "240pt"):
        (work / "a.md").write_text(f"```mermaid {{width={width}}}\n{short}\n```\n", encoding="utf-8")
        subprocess.run([MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest"], cwd=work, capture_output=True)
        textpage = pdfium.PdfDocument((work / "a.pdf").read_bytes())[0].get_textpage()
        sizes.append(printed_size(textpage, textpage.get_text_range().index("first")))
    if abs(sizes[1] / sizes[0] - 2) > 0.01:
        problems.append(f"a given width is not kept: labels of {sizes}")


CHECKS = (
    tables, keeping, pagination, diagrams, fits, headers, balance, kinsoku, headings, spanning,
    spacing, inside_the_page, titles, author_lines, small_type, typefaces, type_scale, widths, collisions, explanations, listings,
    samples,
)
# The checks long enough to be worth dividing: their cases do not depend on one another.
DIVIDED = {"tables": 8, "keeping": 4, "pagination": 6, "balance": 3, "spacing": 4}


def run(task):
    """One check, or one share of it, in a directory of its own."""
    global share
    name, share = task
    problems.clear()
    printed = io.StringIO()
    with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(printed):
        try:
            globals()[name](Path(directory))
        except SystemExit as error:
            problems.append(f"{name} stopped: {error.code}")
        except Exception:
            problems.append(f"{name} failed: {traceback.format_exc()}")
    return list(problems), printed.getvalue()


def main():
    wanted = sys.argv[2:]
    unknown = set(wanted) - {check.__name__ for check in CHECKS}
    if unknown:
        sys.exit(f"no such check: {', '.join(sorted(unknown))}")
    tasks = [
        (check.__name__, (number, DIVIDED.get(check.__name__, 1)))
        for check in CHECKS
        if not wanted or check.__name__ in wanted
        for number in range(DIVIDED.get(check.__name__, 1))
    ]
    try:
        parallel = jobs()
    except ValueError as error:
        sys.exit(str(error))
    with ProcessPoolExecutor(max_workers=parallel) as pool:
        results = list(pool.map(run, tasks))
    for _, printed in results:
        print(printed, end="")
    found = [problem for part, _ in results for problem in part]
    print("\n".join(found) or "layout checks passed")
    sys.exit(bool(found))


if __name__ == "__main__":
    main()
