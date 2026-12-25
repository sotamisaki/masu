#!/bin/sh
# Build every example with the given binary and print one SHA-256 per document.
# Each document is built three times; any difference is a failure.
#
# usage: reproducibility.sh <masu> <examples-dir> <work-dir>
set -eu
bin=$1
examples=$2
work=$3

hash() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1
}

mkdir -p "$work"
cp -R "$examples/." "$work/src"
cd "$work/src"
for doc in features/paper.md japanese/paper.md specification/spec.md title-rules/ruled.md diagrams/diagrams.md; do
    name=$(dirname "$doc")
    theme=academic
    [ "$name" = specification ] && theme=specification
    first=
    for _ in 1 2 3; do
        "$bin" build "$doc" --theme "$theme" -o "$work/$name.pdf" >/dev/null
        sum=$(hash "$work/$name.pdf")
        if [ -n "$first" ] && [ "$sum" != "$first" ]; then
            echo "NOT REPRODUCIBLE: $name" >&2
            exit 1
        fi
        first=$sum
    done
    "$bin" verify "$work/$name.pdf" --rebuild >/dev/null
    echo "$sum  $name"
done
