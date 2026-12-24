#!/usr/bin/env python3
"""Check typesetting rules on the finished PDF, which unit tests cannot see.

usage: layout-check.py <masu executable>

Needs `pypdfium2`. Three sweeps:
- tables pushed down a page line by line: no row may vanish or be left alone;
- two-column documents of growing length: balancing keeps the page count;
- Japanese text at varying offsets: no line starts or ends where it must not.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import pypdfium2 as pdfium

MASU = str(Path(sys.argv[1]).resolve())
NO_START = set("、。，．）」』】〕〉》！？ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮー々・：；")
NO_END = set("（「『【〔〈《")
problems = []


def build(work, markdown, *options):
    (work / "a.md").write_text(markdown, encoding="utf-8")
    run = subprocess.run(
        [MASU, "build", "a.md", "-o", "a.pdf", "--no-manifest", *options],
        cwd=work, capture_output=True, text=True,
    )
    if run.returncode or "warning" in run.stderr:
        sys.exit(run.stderr)
    return pdfium.PdfDocument((work / "a.pdf").read_bytes())


def tables(work):
    for columns in (1, 2):
        for rows in (3, 14, 40):
            for offset in range(20, 56):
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


def balance(work):
    sentence = "Reproducible typesetting depends on every input being named and local. "
    for sections in range(1, 22):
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


with tempfile.TemporaryDirectory() as directory:
    for check in (tables, balance, kinsoku):
        check(Path(directory))
print("\n".join(problems) or "layout checks passed")
sys.exit(bool(problems))
