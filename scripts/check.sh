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
sh scripts/dev.sh test-scripts
cargo test --workspace --locked --no-fail-fast
# One development build serves all that follows; the fonts are already verified.
cargo build --locked -p masu-cli
built=${CARGO_TARGET_DIR:-$PWD/target}/debug/masu
[ -f "$built" ] || built=$built.exe
export MASU="$built" MASU_FONTS_READY=1
sh scripts/dev.sh test-wrappers
sh scripts/dev.sh test-repro
sh scripts/dev.sh test-layout

echo "all checks passed"
