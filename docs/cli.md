# CLI reference

```
masu <command> [options]
```

`--json` works with every command: stdout then carries exactly one JSON object,
`{ "ok", "command", "result", "diagnostics" }`, with `"error"` (`document`,
`usage` or `io`) on failure. Without it, results go to stdout and diagnostics to
stderr. `--version` and `--help` are always plain text.

## Commands

| Command | Does |
|---|---|
| `init [dir]` | create `masu.toml`, `paper.md`, `references.bib`; never overwrites |
| `build [source]` | compile to PDF and write `<output>.manifest.json` |
| `check [source]` | compile in memory and report; writes nothing |
| `verify <pdf>` | compare the PDF and its inputs with the manifest |
| `themes` | list built-in themes |
| `doctor` | versions, platform, fonts, and a self-test |
| `mcp` | [MCP server](mcp.md) on stdin/stdout (`--root <dir>`) |

`source` may be `-` for stdin; without it, `[document] source` from
`masu.toml` is used.

## Options of `build` and `check`

| Option | Meaning |
|---|---|
| `-o, --output <pdf>` | (`build`) output file; must end in `.pdf` |
| `--no-manifest` | (`build`) do not write the manifest |
| `--config <file>` | configuration instead of the nearest `masu.toml` |
| `--root <dir>` | nothing outside this directory is read |
| `--theme <name or dir>` | theme |
| `--paper`, `--columns`, `--language` | common [settings](configuration.md) |
| `--bibliography <file>`, `--csl <name or file>` | citations |
| `--set key=value` | any setting; repeatable |
| `--font-dir <dir>` | extra fonts inside the root; repeatable |
| `--source-date-epoch <secs>` | timestamp when the document has no date; default `$SOURCE_DATE_EPOCH` |

## Options of `verify`

`--manifest <file>`, `--rebuild` (compile again and compare bytes),
`--root <dir>` (needed if the recorded root is not above or below the manifest).

## Exit codes

| Code | Meaning |
|---|---|
| 0 | success |
| 1 | the document has errors |
| 2 | bad arguments, configuration or front matter |
| 3 | verification mismatch (also a failed `doctor` self-test) |
| 4 | file could not be read or written |

## Diagnostics

Each has `severity`, `code`, `message` and, where known, `file`, `line`, `hint`.
Errors: `missing-reference`, `duplicate-label`, `invalid-label`,
`missing-citation`, `missing-bibliography`, `unsupported-citation`,
`invalid-bibliography`, `math`, `unsupported-html`, `unsupported-diagram`,
`unsupported-syntax`, `unsafe-link`, `remote-image`, `unsupported-image`,
`invalid-image`, `invalid-width`, `path-denied`, `missing-file`,
`resource-limit`, `missing-glyph`, `invalid-font`, `unknown-theme`,
`invalid-theme`, `invalid-config`, `invalid-front-matter`, `invalid-setting`,
`typesetting`, `internal`. Warnings include `missing-footnote`,
`unused-footnote`, `unknown-field`, `unsupported-option`, `invalid-orcid`,
`invalid-doi`, `unknown-attribute`, `equation-too-wide`,
`table-cell-overflow`, `table-too-wide`, `diagram-text-too-small`,
`code-line-wrapped`.
