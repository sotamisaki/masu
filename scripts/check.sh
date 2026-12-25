#!/bin/sh
# Everything CI checks that one machine can: run before every commit.
# Keep in step with .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/.."

sh scripts/fetch-fonts.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
npx --yes --package typescript@5.9.3 tsc --noEmit --strict --module nodenext packages/javascript/index.d.ts
mkdir -p target/check
python3 scripts/licenses.py target/check/THIRD_PARTY_LICENSES
cargo test --workspace --locked --no-fail-fast
sh scripts/dev.sh test-repro
sh scripts/dev.sh test-layout

echo "all checks passed"
