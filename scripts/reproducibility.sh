#!/bin/sh
# Build every example as its front matter asks and print one SHA-256 per
# document. Each is built three times and rebuilt by `verify`; any difference is
# a failure, as is a theme other than the one asked for, or a published PDF
# that no longer matches its source. A few documents are also built with every
# built-in theme named on the command line.
#
# usage: reproducibility.sh <masu> <examples-dir> <work-dir>
set -eu
bin=$1
examples=$(cd "$2" && pwd)
work=$3
unset SOURCE_DATE_EPOCH

hash() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1
}

# The theme named in the front matter, or the default.
declared() {
    theme=$(awk 'NR == 1 && $0 !~ /^---/ { exit } NR > 1 && /^---/ { exit } /^theme:/ { print $2 }' "$1" | tr -d '\r')
    echo "${theme:-academic}"
}

# build <document> <name> <expected theme> [option...]
build() {
    doc=$1 name=$2 theme=$3
    shift 3
    first=
    for _ in 1 2 3; do
        "$bin" build "$doc" "$@" -o "$work/$name.pdf" >/dev/null
        sum=$(hash "$work/$name.pdf")
        if [ -n "$first" ] && [ "$sum" != "$first" ]; then
            echo "NOT REPRODUCIBLE: $name" >&2
            exit 1
        fi
        first=$sum
    done
    if ! tr -d ' \r\n' <"$work/$name.pdf.manifest.json" | grep -q "\"theme\":{\"name\":\"$theme\""; then
        echo "WRONG THEME: $name should use $theme" >&2
        exit 1
    fi
    "$bin" verify "$work/$name.pdf" --rebuild >/dev/null
}

mkdir -p "$work"
work=$(cd "$work" && pwd)
cp -R "$examples/." "$work/src"
cd "$work/src"
for doc in $(find . -name '*.md' | sed 's|^\./||' | LC_ALL=C sort); do
    name=$(printf '%s' "${doc%.md}" | tr / -)
    build "$doc" "$name" "$(declared "$doc")"
    published=$examples/${doc%.md}.pdf
    # Stress samples are built but not published.
    case $doc in stress/*) published= ;; esac
    if [ -n "$published" ] && ! cmp -s "$published" "$work/$name.pdf"; then
        echo "STALE: $published (rebuild it with: masu build ${doc} --no-manifest)" >&2
        exit 1
    fi
    echo "$first  $name"
done
for doc in features/paper.md japanese/paper.md title-rules/ruled.md; do
    for theme in academic report minimal specification; do
        name=$(printf '%s' "${doc%.md}" | tr / -)--$theme
        build "$doc" "$name" "$theme" --theme "$theme"
        echo "$first  $name"
    done
done
