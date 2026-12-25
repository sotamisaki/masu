# Reproducibility specification

## Levels

| Level | Meaning | How Masu shows it |
|---|---|---|
| 1 Content | the same input text, assets and settings were used | `content_sha256`, source and asset hashes |
| 2 Layout | the same pagination | page count; `verify --rebuild` reports it separately when bytes differ |
| 3 Binary | identical PDF bytes | SHA-256 of the output |

**Guarantee:** level 3 for the same Masu version, sources, assets, fonts,
theme, settings and `SOURCE_DATE_EPOCH`, in the environments listed as measured
below. Nothing is promised across Masu versions.

## What is fixed

- Typst, typst-pdf, comrak, hayagriva, merman and typst-assets are pinned to exact
  versions; `Cargo.lock` pins everything else.
- Fonts are embedded; system fonts are never read. Extra fonts are hashed.
- No current time, user name, host name or absolute path goes into the PDF or
  the manifest. The creation date comes from `date` or `SOURCE_DATE_EPOCH`, or
  is omitted. Time zone and locale are not consulted.
- CRLF and a leading BOM in Markdown are normalised.
- No network.

## Manifest

`<output>.manifest.json` records: schema, Masu and renderer versions,
platform (OS, architecture, target, profile), build inputs (source, config, font
directories, overrides, resolved settings), project root relative to the
manifest, hashes of sources, assets, fonts and theme, `content_sha256`, the
output's hash, size and page count, and the reproducibility settings.
`masu verify` checks all of it; `--rebuild` also compiles again. Platform
differences alone do not fail verification.

## Measurements

Masu 0.1.0, 2026-12-25. Each document was built three times and checked
with `verify --rebuild` (`scripts/reproducibility.sh`).

| Document | SHA-256 |
|---|---|
| `examples/features` (academic) | `eedce135030b864ed3d01a4ff0f60aa0999be5106a9c8bb6b0c1df9dafcf5559` |
| `examples/japanese` (academic) | `34b4bc295b09d19aec41e4b64741bbd3a1980da956415b98eb743c9a024096b3` |
| `examples/specification` (specification) | `76b597fba460da0921008192c8bd4d5b5781a39c769add3202eed7858b92ac3d` |
| `examples/title-rules/ruled` (academic) | `b5740dd1efea50c4b486927d736b31e675a0660976d917e98d4ff02f4ea29bbe` |
| `examples/diagrams` (academic) | `2ceda2b686908869ea18f6d67616696059c022def9812d1472cdd7348bf4e7ab` |

All five hashes were identical in every environment below.

| Environment | How it ran |
|---|---|
| macOS arm64 (macOS 15) | native |
| macOS arm64, network denied with `sandbox-exec` | native |
| macOS x86-64 | under Rosetta 2, not on Intel hardware |
| Linux arm64, Alpine 3.22 | container on an arm64 Mac, no network, non-root |
| Linux x86-64, Alpine 3.22 | emulated container, no network, non-root |

**Not measured:** Windows (the executables were cross-compiled and have never
been run), x86-64 hardware, glibc-based distributions beyond the package checks,
hosted AI sandboxes, and GitHub Actions. The CI workflow is written to compare
all six targets natively but has not run.
