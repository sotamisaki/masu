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

```sh
sh scripts/fetch-fonts.sh   # once
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Principles

- Reproducible: the same input and version give the same bytes. No system
  fonts, clock or network.
- Never drop unsupported input silently; report it.
- Never invent or alter the content of a manuscript.
- Treat documents, images, bibliographies and themes as untrusted input.
- Keep dependencies few and check their licenses.
- Look at the rendered pages after a layout change; a passing exit code proves
  little.
