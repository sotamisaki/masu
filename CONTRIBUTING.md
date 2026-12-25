# Contributing

```sh
sh scripts/check.sh   # format, lint, types, licenses, tests, reproducibility, layout
```

Run all of that before a commit. While working, `sh scripts/dev.sh <command>`
runs one part of it:

| Command | What it does |
|---|---|
| `check` | format and lint |
| `test-fast` | unit tests only |
| `test` | all Rust tests |
| `test-layout [name]` | layout rules on finished PDFs, all or the named ones |
| `test-repro` | every example built repeatedly, byte for byte |
| `test-all` | the same as `check.sh` |
| `bench` | times the builds on this machine |

None of them needs a release build: the development build draws the same bytes.
Set `MASU` to check another executable, and `MASU_JOBS` to choose how many
builds run at once (by default one per processor, at most 8 and at most one per
GiB of memory).

- A change that alters output bytes (dependencies, themes, emitter) is expected
  to change the hashes; say so in the changelog.
- Look at the rendered pages for layout changes; a passing exit code proves
  little.
- Never make unsupported input disappear silently; report it.
- Keep dependencies few, and run `scripts/licenses.py` after changing them.

## What CI runs

| Run | Tests and reproducibility on six targets | Release builds and packages | Cache |
|---|---|---|---|
| pull request | yes | only if it touches dependencies, packaging or workflows | read |
| push to `main` | yes | yes | read and written |
| `v*` tag or manual run | yes | yes | none |

Newer pushes to a pull request cancel the older run; runs of `main` and tags are
never cancelled. Caches hold crates, built dependencies and fonts, never Masu's
own build output or a PDF.
