# Installation

**Nothing has been published yet.** Only "from source" works today. The other
rows describe what the packaging scripts produce and how it will be installed
once a release is made.

| Method | Command | Status |
|---|---|---|
| From source | `sh scripts/fetch-fonts.sh && cargo install --locked --path crates/masu-cli` | works |
| GitHub Releases | unpack the archive, put `masu` on `PATH` | not published |
| PyPI | `pip install masu` | not published |
| npm | `npm install masu` | not published |
| crates.io | `cargo add masu` | not published |
| Homebrew | formula template in [`packaging/homebrew`](../packaging/homebrew/masu.rb) | not published |

The released executables need neither Rust nor Typst. Linux builds are static
(musl) and run on glibc and musl distributions.

## From source

Requires Rust 1.95 or newer (the repository pins 1.100.0), `curl`, and about
8 GB of free disk for the build. `scripts/fetch-fonts.sh` downloads the Noto
CJK JP and Source Sans 3 fonts from pinned upstream revisions and checks their
SHA-256 against `assets/fonts.sha256`. This is the only step that uses the
network besides downloading crates.

## Building the distributable packages locally

```sh
# one executable per target in dist/bin/masu-<target>[.exe], then:
python3 scripts/licenses.py dist/THIRD_PARTY_LICENSES
python3 scripts/package.py      # release archives, wheels, npm tarballs, SHA256SUMS
python3 scripts/bundle.py       # portable AI bundle
sh scripts/verify-packages.sh   # install them into clean directories and test
```

Both packaging scripts package the executables they find; with `--require-all`,
which CI and releases use, they fail unless every released target is there.
How releases are published and verified is in [release](release.md).
