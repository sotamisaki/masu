# Contributing

```sh
sh scripts/fetch-fonts.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p masu-cli
sh scripts/reproducibility.sh "$PWD/target/release/masu" "$PWD/examples" "$PWD/target/repro"
```

- A change that alters output bytes (dependencies, themes, emitter) is expected
  to change the hashes; say so in the changelog.
- Look at the rendered pages for layout changes; a passing exit code proves
  little.
- Never make unsupported input disappear silently; report it.
- Keep dependencies few, and run `scripts/licenses.py` after changing them.
