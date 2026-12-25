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

Masu 0.1.0, 2026-12-25. `scripts/reproducibility.sh` builds every example three
times, checks each with `verify --rebuild` and prints these hashes.

| Document | SHA-256 |
|---|---|
| `academic-english-double-paper` | `11ed64c0c1be19543060de7ed3292aea6e516ece0376b02113a599e537944d29` |
| `academic-english-single-paper` | `332a40745e4114992d9a63556025511948bfeb56606fc3062023a73e61ea69c1` |
| `academic-japanese-double-paper` | `68c48fa6a3b4b47eb73fc3716790962d224889ea3576b0452e36f32ff3d69ba5` |
| `academic-japanese-single-paper` | `0a0c5b0346d396f8b5e5b09e070e5483eb54c93ed7c9bb4209bc0f51af73e45b` |
| `diagrams-diagrams` | `9c648a7322c44cadadc11b33f212c4c7b1b826c3c1c9241780eb41cb28169932` |
| `features-paper` | `da5d9b288c9f9b3572c4087531a154f9fb22c86064c2e19d458eb88885a2c697` |
| `japanese-paper` | `f9c55c2b76c2fd01a7c103f99e0bde29aed04c0c390a35302fe2970dc0713f06` |
| `specification-spec` | `fef299c13615f5bfb951bd60496153b4fe4444aeee517f041d538aa059649516` |
| `stress-bibliography-bibliography` | `3c7ebf56244c80ba52af6d269161bf3869b983d546e523be8e8172447e84111f` |
| `stress-equations-equations` | `486f7fae6576a549c494f374419b090d146445e90b303e2cd6a0689481cec42d` |
| `stress-long-table-long-table` | `470b8e33e178dbfe2f68bc742cf9924554eca554d4b9b219a2df9c536dbffa98` |
| `stress-long-title-long-title` | `c230bc0e892cf98b62a8a963f727bbb20b6a5ae07b8749cefcf213f760b99ed7` |
| `stress-page-breaks-page-breaks` | `bb5da25b7ac294a057d39c5ca423ef6b26fe830cd64eca54702bfffd157d2632` |
| `title-rules-bottom` | `abe7f617f57233de4f5dc4a9a46da3770f93aa478c9a9f213857888b1bc36b87` |
| `title-rules-japanese` | `1d080778f3fc30247ed8185ed1fe84197cc3b57a14c97ba3bbe02593d0a65c55` |
| `title-rules-none` | `749a08bb32b45a118198cc07a52fdacd1a618704c0ada79ac6d2f882954a3c5a` |
| `title-rules-ruled` | `13cdf89f50fdf66771f65e3f7a8eab31b3325b7cc9b756aae16fb056124284d2` |
| `title-rules-top` | `a6094df6cede6661387d90e5bd15aab2bd6abc500212f57cf4943c42a018a97d` |
| `typography-fonts-fonts` | `2c11dab396a544e62cc1db14fa64b8e1ceea0b03535f42d899b5232fc53816b6` |
| `typography-headings-headings` | `8403505a238a2c414cff04aeccdca69aa01c33f7600483f2bc38f06d66e8ee62` |
| `typography-spacing-spacing` | `1448ecc3c8b1fe0542e34c26ec07fb018773c5a8716d8f526b2f42138edcb67b` |

These were measured natively on macOS arm64. CI runs the same script on all six
targets and fails if a hash differs between them; it has not yet run on this
version of the layout. Measurements of the earlier layout under Rosetta 2 and in
Linux containers no longer apply and have not been repeated.
