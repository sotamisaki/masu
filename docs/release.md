# Release process

Nothing has been released. Publishing needs the maintainer's explicit action.

1. Update versions (`Cargo.toml`, `packages/python`, `packages/javascript`,
   `scripts/package.py`) and `CHANGELOG.md`.
2. Push and wait for CI: lint, native tests on six targets, identical PDF hashes
   across them, package installation checks.
3. Download the `distributions` artifact and check `SHA256SUMS`.
4. Tag, create the GitHub Release with the archives and the AI bundle.
5. PyPI: `twine upload dist/python/*`.
6. npm: publish the six `masu-<os>-<cpu>` packages first, then `masu`.
7. crates.io: `cargo publish -p masu`, then `-p masu-cli`. See the
   blocker below.
8. Homebrew: fill the version and hashes into `packaging/homebrew/masu.rb`
   in a tap repository.

## Open items before the first release

- **crates.io:** `masu-cli` enables `bundled-fonts`, but the font files
  (tens of MB) are not in the crate and exceed the registry's size limit. The
  library can be published without the feature (`cargo package -p masu`
  passes locally); `cargo install masu-cli` cannot work until the fonts are
  provided another way.
- **Names:** `masu` was free on crates.io, npm, PyPI and Homebrew when
  checked on 2026-12-25; recheck before publishing. The npm platform packages
  are additional names to claim.
- **CI has never run on GitHub.**
- **CSL styles:** see [licenses](licenses.md).
