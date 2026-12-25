#!/bin/sh
# The checks of everyday work, from quickest to most complete.
#
# usage: dev.sh <command>
#   check               format and lint
#   test-fast           unit tests
#   test                all Rust tests
#   test-layout [name]  layout rules on finished PDFs, all or the named ones
#   test-repro          every example built repeatedly, byte for byte
#   test-all            everything, as required before a commit (check.sh)
#   bench               time the builds and checks on this machine
#
# The layout and reproducibility checks use the development build, which draws
# the same bytes as a release build and takes seconds to bring up to date. Set
# MASU to check another executable.
set -eu
cd "$(dirname "$0")/.."

masu() {
    if [ -n "${MASU:-}" ]; then
        printf '%s\n' "$(cd "$(dirname "$MASU")" && pwd)/$(basename "$MASU")"
    else
        cargo build --locked -p masu-cli >&2
        printf '%s\n' "${CARGO_TARGET_DIR:-$PWD/target}/debug/masu"
    fi
}

python() {
    [ -x target/check/venv/bin/python ] || python3 -m venv target/check/venv
    target/check/venv/bin/pip install --quiet pypdfium2==5.16.0
    target/check/venv/bin/python "$@"
}

command=${1:-}
[ $# -eq 0 ] || shift
case $command in
check)
    sh scripts/fetch-fonts.sh
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    ;;
test-fast)
    sh scripts/fetch-fonts.sh
    cargo test --workspace --lib --bins --locked
    ;;
test)
    sh scripts/fetch-fonts.sh
    cargo test --workspace --locked --no-fail-fast
    ;;
test-layout)
    sh scripts/fetch-fonts.sh
    bin=$(masu)
    python scripts/layout-check.py "$bin" "$@"
    ;;
test-repro)
    sh scripts/fetch-fonts.sh
    bin=$(masu)
    rm -rf target/check/repro
    sh scripts/reproducibility.sh "$bin" "$PWD/examples" "$PWD/target/check/repro"
    ;;
test-all)
    sh scripts/check.sh
    ;;
bench)
    sh scripts/fetch-fonts.sh
    bin=$(masu)
    python scripts/bench.py "$bin"
    ;;
*)
    sed -n '2,/^set -eu/s/^# \{0,1\}//p' "$0" >&2
    exit 2
    ;;
esac
