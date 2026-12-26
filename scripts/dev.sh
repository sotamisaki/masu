#!/bin/sh
# The checks of everyday work, from quickest to most complete.
#
# usage: dev.sh <command>
#   check               format and lint
#   test-fast           unit tests
#   test                all Rust tests
#   test-layout [name]  layout rules on finished PDFs, all or the named ones
#   test-repro          every example built repeatedly, byte for byte
#   test-scripts        the scripts themselves: failures, job counts, CI scope
#   test-wrappers       the Python and JavaScript packages against the build
#   test-all            everything, as required before a commit (check.sh)
#   bench [option...]   time builds and checks on this machine; `bench --help`
#
# The layout and reproducibility checks use the development build, which draws
# the same bytes as a release build and takes seconds to bring up to date. Set
# MASU to check another executable.
set -eu
cd "$(dirname "$0")/.."

# Prints the executable to check. A failure has to leave the function with its
# status: `set -e` does not reach into `bin=$(masu)`, and a build that failed
# would otherwise leave an older executable to be checked.
masu() {
    if [ -n "${MASU:-}" ]; then
        if [ ! -f "$MASU" ] || [ ! -x "$MASU" ]; then
            echo "MASU is not an executable file: $MASU" >&2
            return 2
        fi
        directory=$(cd "$(dirname "$MASU")" && pwd) || return $?
        printf '%s\n' "$directory/$(basename "$MASU")"
    else
        cargo build --locked -p masu-cli >&2 || return $?
        built=${CARGO_TARGET_DIR:-$PWD/target}/debug/masu
        [ -f "$built" ] || built=$built.exe
        if [ ! -f "$built" ]; then
            echo "the build left no executable at $built" >&2
            return 1
        fi
        printf '%s\n' "$built"
    fi
}

fonts() {
    # test-all fetches and verifies them once for all of its steps.
    [ "${MASU_FONTS_READY:-}" = 1 ] || sh scripts/fetch-fonts.sh
}

# The first Python that runs; Windows has no `python3`.
host_python() {
    for candidate in python3 python; do
        if "$candidate" -c '' >/dev/null 2>&1; then
            "$candidate" "$@"
            return
        fi
    done
    echo "python is needed" >&2
    return 1
}

python() {
    venv=target/check/venv
    [ -x "$venv/bin/python" ] || host_python -m venv "$venv"
    "$venv/bin/python" -c 'from importlib.metadata import version; raise SystemExit(version("pypdfium2") != "5.16.0")' \
        2>/dev/null || "$venv/bin/pip" install --quiet pypdfium2==5.16.0
    "$venv/bin/python" "$@"
}

command=${1:-}
[ $# -eq 0 ] || shift
case $command in
check)
    fonts
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    ;;
test-fast)
    fonts
    cargo test --workspace --lib --bins --locked
    ;;
test)
    fonts
    cargo test --workspace --locked --no-fail-fast
    ;;
test-layout)
    fonts
    bin=$(masu)
    python scripts/layout-check.py "$bin" "$@"
    ;;
test-repro)
    fonts
    bin=$(masu)
    rm -rf target/check/repro
    sh scripts/reproducibility.sh "$bin" "$PWD/examples" "$PWD/target/check/repro"
    ;;
test-scripts)
    host_python -m unittest discover -s scripts/tests
    ;;
test-wrappers)
    fonts
    bin=$(masu)
    export MASU_BINARY="$bin" PYTHONDONTWRITEBYTECODE=1
    (cd packages/python && host_python -m unittest discover -s tests)
    node --test packages/javascript/test/api.test.js
    ;;
test-all)
    sh scripts/check.sh
    ;;
bench)
    fonts
    bin=$(masu)
    python scripts/bench.py "$bin" "$@"
    ;;
*)
    sed -n '2,/^set -eu/s/^# \{0,1\}//p' "$0" >&2
    exit 2
    ;;
esac
