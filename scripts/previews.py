#!/usr/bin/env python3
"""Draw the README images from the published PDFs.

usage: previews.py   (needs `pypdfium2` and `pillow`; run scripts/examples.sh first)
"""
from pathlib import Path

import pypdfium2 as pdfium
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
BORDER = (198, 198, 198)
SAMPLES = {
    "academic-english-single": "academic/english-single/paper",
    "academic-english-double": "academic/english-double/paper",
    "academic-japanese-single": "academic/japanese-single/paper",
    "academic-japanese-double": "academic/japanese-double/paper",
    "report": "report/report",
    "minimal": "minimal/essay",
    "specification": "specification/spec",
    "features": "features/paper",
    "diagrams": "diagrams/diagrams",
}


def first_page(sample, width):
    page = pdfium.PdfDocument(ROOT / "examples" / f"{sample}.pdf")[0]
    image = page.render(scale=width / page.get_width()).to_pil().convert("RGB")
    ImageDraw.Draw(image).rectangle([0, 0, image.width - 1, image.height - 1], outline=BORDER)
    return image


target = ROOT / "docs/assets/examples"
target.mkdir(parents=True, exist_ok=True)
for name, sample in SAMPLES.items():
    first_page(sample, 520).save(target / f"{name}.png", optimize=True)

# The image at the head of the README: four English pages side by side.
sheet = Image.new("RGB", (2200, 784), (244, 244, 242))
for i, sample in enumerate(["features/paper", "title-rules/ruled", "report/report", "specification/spec"]):
    sheet.paste(first_page(sample, 520), (24 + i * 544, 24))
sheet.save(ROOT / "docs/assets/preview.png", optimize=True)
