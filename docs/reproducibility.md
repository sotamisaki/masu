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
| `academic-english-double-paper` | `37efa51beedda7ee1af3f5ddad83e9d085c0aa60587da1b9719449d4aab50e21` |
| `academic-english-single-paper` | `5ffd194cf3b210a7190be4341975da9de8e8ce7260f2a05ac8796497b1b34e9e` |
| `academic-japanese-double-paper` | `f79669e867b639c1e30270c1bafd100c90be6f24b0fbf13456c5c51b2ccb1dea` |
| `academic-japanese-single-paper` | `c3463f41753cbf8c49c105007d3e6d5276b51c371fe256310e1fa6e6f26f485b` |
| `diagrams-diagrams` | `9cf1c0aa6b45e9d94a5678ab6a5d8fe5efcf636de9b64e82cc8af6b4198f7948` |
| `features-paper` | `694ac0570a932b6b235d660bc23b312f2884906372bed50d17d8fc4c53ec1380` |
| `japanese-paper` | `eafe4577dc35e5dc982c142cb6a02945f305cd1ab6bbd3c3b48eeea87dc50d35` |
| `minimal-essay` | `b62270b39c467b1378d6d1a0eb47db517b6958e9129b7bee077b322b2fcb2c6a` |
| `report-report` | `9f66165a86543a1cf76dbf737de3f5454038a181f6a996bcbab70af6046045e8` |
| `specification-spec` | `fef299c13615f5bfb951bd60496153b4fe4444aeee517f041d538aa059649516` |
| `stress-bibliography-bibliography` | `fdb856b0f8e21c29cc2712e039ec7cfb8e3b22a322244d1418722661578bfbea` |
| `stress-columns-columns` | `19bc9f3723b4c7662b050099127f877cf3e504bdb0afb6c284a9229504c6bae6` |
| `stress-diagrams-diagrams` | `c228d1310202fc8a2bfaa9f439533efe07f4cbb9844d958ae921afe56605a9f9` |
| `stress-equations-equations` | `486f7fae6576a549c494f374419b090d146445e90b303e2cd6a0689481cec42d` |
| `stress-long-table-long-table` | `470b8e33e178dbfe2f68bc742cf9924554eca554d4b9b219a2df9c536dbffa98` |
| `stress-long-title-long-title` | `37debaaf4d965cb6f39bb6cc00cc47e337ce6e6cff9d4149d3b5a3ab464a95c4` |
| `stress-names-it's a (copy) [1] #2-paper` | `e0cde51f0e22c82712b4176561622477c9959d61ef391abe2c0b8df2305edab1` |
| `stress-names-見本 report-paper` | `a8db848d47876a5753a947523898c7769bff596eba87702a1af79b7769387570` |
| `stress-page-breaks-page-breaks` | `bb5da25b7ac294a057d39c5ca423ef6b26fe830cd64eca54702bfffd157d2632` |
| `title-rules-bottom` | `11ec463f12dd4c5145b046998fbda60642656c0ea45781dcf5b5fb7c85701a80` |
| `title-rules-japanese` | `b69ee9506bcf8c8c590dbcca555cf9b4c3fcd12ea392658a4406f13f2ad85212` |
| `title-rules-none` | `a0076e1d839dfc5247216bc1a0299320bc5566b5d24080741027a64a8e3aabe2` |
| `title-rules-ruled` | `4e52bf6623798d15f4940678de504bb49628a02ad1ed50182495fdcdab4cd598` |
| `title-rules-top` | `1b7a093bd82ad6cf236311c79851c9ccf75b49eef3b8b138206b4a506d36856a` |
| `typography-fonts-fonts` | `2ecb5fcb1a2a71ed0f888ad20f7048d0066e5d926ec5b0be3e910bc9d4009b75` |
| `typography-headings-headings` | `83961db1d274bc302aea52a822fad88a197d5af4b6d00b1cd1b38e93fdbe81b3` |
| `typography-spacing-spacing` | `1448ecc3c8b1fe0542e34c26ec07fb018773c5a8716d8f526b2f42138edcb67b` |
| `features-paper--academic` | `694ac0570a932b6b235d660bc23b312f2884906372bed50d17d8fc4c53ec1380` |
| `features-paper--report` | `1429685c2bedba5d4b26543fa22efc03cd87e75027d4800d078142681d397b95` |
| `features-paper--minimal` | `9f142b4c7fbafbee7701703085367ab49a2c89fe95a12830ca5508ad0c601712` |
| `features-paper--specification` | `ca62c3c803596dc18bfa098c1142728d42c2748e663ac38dce896c23c87382d6` |
| `japanese-paper--academic` | `eafe4577dc35e5dc982c142cb6a02945f305cd1ab6bbd3c3b48eeea87dc50d35` |
| `japanese-paper--report` | `45c81de4f7a46a19872bb0c1149f25beb3309ab52ee9eeabeb4f917bb9485766` |
| `japanese-paper--minimal` | `6dd10d0d1738c022cc9c165c51f049025c31637d1331e7ddb7e138de225e2f8f` |
| `japanese-paper--specification` | `b4a274b27133c84fcf79f5cdc4f9126ac89336b955932a10a471bc8efed839e2` |
| `title-rules-ruled--academic` | `4e52bf6623798d15f4940678de504bb49628a02ad1ed50182495fdcdab4cd598` |
| `title-rules-ruled--report` | `bf5f29a83b1d190cdd0a85231fc76aa9b6dd84f4ef06e45dd0707289e7c38236` |
| `title-rules-ruled--minimal` | `497c77830052cc57d0c50267b9f0da723a70b9b69d0cbd68419001fabb435b35` |
| `title-rules-ruled--specification` | `9ede67f08f8b0d2617280460c4c14e48147f8ed3344c2c52ce33a7dd3cd05c26` |

These were measured natively on macOS arm64 with the development build, which
writes the same bytes as the release build for these documents. CI runs the same
script on all six targets and fails if a hash differs between them; it has not
yet run on this version of the layout. Measurements of the earlier layout under
Rosetta 2 and in Linux containers no longer apply and have not been repeated.
