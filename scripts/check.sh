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
cargo build --release --locked -p masu-cli
rm -rf target/check/repro
sh scripts/reproducibility.sh "$PWD/target/release/masu" "$PWD/examples" "$PWD/target/check/repro"
[ -x target/check/venv/bin/python ] || python3 -m venv target/check/venv
target/check/venv/bin/pip install --quiet pypdfium2==5.16.0
target/check/venv/bin/python scripts/layout-check.py target/release/masu

echo "all checks passed"
