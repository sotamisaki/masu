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
| `test-scripts` | the scripts themselves: failed builds, job counts, CI scope, releases, versions |
| `test-wrappers` | the Python and JavaScript packages against the build |
| `test-all` | the same as `check.sh` |
| `bench` | times documents, builds and checks; `--full` adds builds from nothing, `--json FILE` keeps the figures |

None of them needs a release build: the development build draws the same bytes.
Set `MASU` to check another executable, and `MASU_JOBS` to choose how many
builds run at once: a whole number from 1, more than 64 taken as 64. By default
one per processor the process may use, at most 8 and at most one per 512 MiB of
free memory, with the limits of a container counted (`scripts/jobs.py`).

- A change that alters output bytes (dependencies, themes, emitter) is expected
  to change the hashes; say so in the changelog.
- Look at the rendered pages for layout changes; a passing exit code proves
  little.
- Never make unsupported input disappear silently; report it.
- Keep dependencies few, and run `scripts/licenses.py` after changing them.

## What CI runs

| Run | Tests and reproducibility on six targets | Release builds and packages | Cache |
|---|---|---|---|
| pull request | yes | unless it only touches what `scripts/ci-scope.py` lists | read |
| push to `main` | yes | yes | read and written |
| manual run | yes | yes, installed on all six | none |
| `v*` tag (through `release.yml`) | yes | yes, installed on all six, then published | none |

A pull request that changes only the engine, themes, tests, documentation or
examples skips them; a file the script does not know does not. The Python and
JavaScript packages are tested against the development build either way.

Newer pushes to a pull request cancel the older run; runs of `main` and releases
are never cancelled. Caches hold crates, built dependencies and fonts, never Masu's
own build output or a PDF.

## Versions and releases

The version is in `Cargo.toml`; change it with `python3 scripts/version.py set`,
never by hand. Only a maintainer's `v*` tag publishes; see
[docs/release.md](docs/release.md). `release.yml` alone may hold write
permissions, and every action is pinned to a commit.
