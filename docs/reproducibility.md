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

Masu 0.1.0, 2026-12-26. `scripts/reproducibility.sh` builds every example with
the theme listed for it in `scripts/themes.tsv`, and a few with each built-in theme (`document--theme`). Each is built
three times and rebuilt by `verify`; the manifest must name the expected theme,
and a published PDF must equal the fresh one byte for byte.

| Document | SHA-256 |
|---|---|
| `academic-english-double-paper` | `e9f7d3a7504824debd7566de731f4c4a35d0c9e0523d98607cf6328ff7b12b92` |
| `academic-english-single-paper` | `9ef93ecfcd8deb4ea3f24e094558d32236ecb551c615a0ee1abf2b0641e731ee` |
| `academic-japanese-double-paper` | `78c7f8c3a808736474817b23ea44d3e321dadd6f36004b91841210b0a0b5b992` |
| `academic-japanese-single-paper` | `7ff0e5366f59edf217ad8902e0a09ca97b185c53cf75af09760950e353090955` |
| `diagrams-diagrams` | `fb6473bb84979408d09cef8b20d27c46c33f9b8ea66fa37ca7b75ede1dd2d1a6` |
| `features-paper` | `c5a4af60132f39d1e6efe98cbe49cc919c98c0cdbe4e51347381a74c752d70ef` |
| `japanese-paper` | `ba530a1aae728fe3775eccaa655304081e47a80635d08bc7abb0ab9f48bd8c5f` |
| `minimal-essay` | `b62270b39c467b1378d6d1a0eb47db517b6958e9129b7bee077b322b2fcb2c6a` |
| `report-report` | `9f66165a86543a1cf76dbf737de3f5454038a181f6a996bcbab70af6046045e8` |
| `specification-spec` | `fef299c13615f5bfb951bd60496153b4fe4444aeee517f041d538aa059649516` |
| `stress-bibliography-bibliography` | `c5a17d89d60c53e4f2c04e73560368e8541b206ed4f7eac546c454a0e9fe0842` |
| `stress-columns-columns` | `8d920dce49b1b3d3c3f9ca661f26a6bc09070903b077ddf33da9aeb04a598dc4` |
| `stress-diagrams-diagrams` | `c228d1310202fc8a2bfaa9f439533efe07f4cbb9844d958ae921afe56605a9f9` |
| `stress-equations-equations` | `1af419638dc38056b14eff34762b742f130822e2db48c91767ae6070804232f7` |
| `stress-long-table-long-table` | `a835907fd175d86b2be7afd78b28ba47139455f5379e9c60d8a03072c81f2aa6` |
| `stress-long-title-long-title` | `a13efd019bd8596b05094c98596356031851355d6aeb14e208d62d79688da685` |
| `stress-names-it's a (copy) [1] #2-paper` | `4567cf914045a3141b8577b81b5a128f3e83e2463eb4a334305e34530519908f` |
| `stress-names-見本 report-paper` | `a8db848d47876a5753a947523898c7769bff596eba87702a1af79b7769387570` |
| `stress-page-breaks-page-breaks` | `7559213be25951954c7ced7cb9809acb0532c6c639b612307ea4c1717a0eca37` |
| `title-rules-bottom` | `11ec463f12dd4c5145b046998fbda60642656c0ea45781dcf5b5fb7c85701a80` |
| `title-rules-japanese` | `f009eb6e36fd382aa66bc22fbf2ff6ac657063b72a7395cf4297d885681b6408` |
| `title-rules-none` | `a0076e1d839dfc5247216bc1a0299320bc5566b5d24080741027a64a8e3aabe2` |
| `title-rules-ruled` | `4740a1bb9d6cb0826b6dcece8fe89764e323d4e430809841f3ea0b75963c940e` |
| `title-rules-top` | `1b7a093bd82ad6cf236311c79851c9ccf75b49eef3b8b138206b4a506d36856a` |
| `typography-equations-equations` | `c902c8e2b5ce2c29a53fdf119710a47c0caeb69deb41715c637f52681141b649` |
| `typography-fonts-fonts` | `9f05b2386399f40ff9bf2bb6bbf767900069f472b3bb7fff1ebde586457d7889` |
| `typography-headings-headings` | `6d219b9f25df8bec210f5c350978b626b3a4bbd6cd2e60fdf613b81e2f472586` |
| `typography-spacing-spacing` | `9c37eac03cc4ccafcd0906e6f180e937946d91b31a0e5d623f613ad8817c6bc4` |
| `features-paper--academic` | `c5a4af60132f39d1e6efe98cbe49cc919c98c0cdbe4e51347381a74c752d70ef` |
| `features-paper--report` | `d87f15fe7ca3754632c3d2ac8c44369629dd69465eab972912f1e145cb9bab98` |
| `features-paper--minimal` | `88b531122754e3bbd3b7a431314232b95fc7f8659c0750574d705a383f8ecd19` |
| `features-paper--specification` | `97c47014f64042e557435e1be25ba802026110bf292d7c72e9788632493b9c89` |
| `japanese-paper--academic` | `ba530a1aae728fe3775eccaa655304081e47a80635d08bc7abb0ab9f48bd8c5f` |
| `japanese-paper--report` | `45c81de4f7a46a19872bb0c1149f25beb3309ab52ee9eeabeb4f917bb9485766` |
| `japanese-paper--minimal` | `6dd10d0d1738c022cc9c165c51f049025c31637d1331e7ddb7e138de225e2f8f` |
| `japanese-paper--specification` | `b4a274b27133c84fcf79f5cdc4f9126ac89336b955932a10a471bc8efed839e2` |
| `title-rules-ruled--academic` | `4740a1bb9d6cb0826b6dcece8fe89764e323d4e430809841f3ea0b75963c940e` |
| `title-rules-ruled--report` | `bf5f29a83b1d190cdd0a85231fc76aa9b6dd84f4ef06e45dd0707289e7c38236` |
| `title-rules-ruled--minimal` | `497c77830052cc57d0c50267b9f0da723a70b9b69d0cbd68419001fabb435b35` |
| `title-rules-ruled--specification` | `9ede67f08f8b0d2617280460c4c14e48147f8ed3344c2c52ce33a7dd3cd05c26` |

These were measured natively on macOS arm64 with the development build, which
writes the same bytes as the release build for these documents. CI runs the same
script on all six targets and fails if a hash differs between them; a release
is built from nothing and publishes only after that comparison passes. Measurements of the earlier layout under
Rosetta 2 and in Linux containers no longer apply and have not been repeated.
