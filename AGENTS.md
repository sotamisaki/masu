# AGENTS.md

Masu compiles Markdown into reproducible PDFs with an embedded Typst.

## Commits

- [Conventional Commits](https://www.conventionalcommits.org/): `type: description`
  or `type(scope): description`.
- The whole subject is 30 to 55 characters long.
- All lowercase.
- Subject only: no body and no footer.
- Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
  `ci`, `chore`.

Example: `fix: keep table notes with their table`

## Checks

Run all checks before every commit, and commit only when they pass:

```sh
sh scripts/check.sh
```

It must end with `all checks passed`. A failure is fixed, not skipped, and this
holds for documentation changes too. If a check cannot run, do not commit; say
what stopped it.

The script runs on one system. After a push, confirm that CI passes on all
platforms.

## Principles

- Reproducible: the same input and version give the same bytes. No system
  fonts, clock or network.
- Never drop unsupported input silently; report it.
- Never invent or alter the content of a manuscript.
- Treat documents, images, bibliographies and themes as untrusted input.
- Keep dependencies few and check their licenses.
- Look at the rendered pages after a layout change; a passing exit code proves
  little.
