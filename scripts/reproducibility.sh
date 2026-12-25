#!/bin/sh
# Build every example with the theme listed in themes.tsv and print one SHA-256 per
# document. Each is built three times and rebuilt by `verify`; any difference is
# a failure, as is a theme other than the one asked for, or a published PDF
# that no longer matches its source. A few documents are also built with every
# built-in theme named on the command line. Every run works in a new directory
# inside <work-dir>, so nothing is left over from an earlier one.
#
# usage: reproducibility.sh <masu> <examples-dir> <work-dir>
set -eu
bin=$1
themes=$(cd "$(dirname "$0")" && pwd)/themes.tsv
examples=$(cd "$2" && pwd)
mkdir -p "$3"
work=$(cd "$3" && mktemp -d "$(pwd)/run.XXXXXX")
unset SOURCE_DATE_EPOCH

python=
for candidate in python3 python; do
    if "$candidate" -c '' >/dev/null 2>&1; then
        python=$candidate
        break
    fi
done
[ -n "$python" ] || { echo "python is needed to read the manifests" >&2; exit 1; }

hash() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum <"$1"; else shasum -a 256 <"$1"; fi | cut -d' ' -f1
}

# The theme a document is to be built with. A document that is not listed in
# themes.tsv is a failure, so a new example cannot go unchecked.
declared() {
    awk -F '\t' -v doc="$1" '{ sub(/\r$/, "") } $2 == doc { print $1; found = 1 } END { exit !found }' "$themes" ||
        { echo "NOT LISTED in $themes: $1" >&2; return 1; }
}

# Whether the manifest records the theme that was asked for.
used() {
    "$python" - "$1" "$2" <<'PY'
import json, sys

with open(sys.argv[1], encoding="utf-8") as manifest:
    sys.exit(json.load(manifest)["theme"]["name"] != sys.argv[2])
PY
}

# build <document> <output> <expected theme> [option...]
# Both paths are relative; the second of the three builds names the document in
# full. Git Bash on Windows does not translate a full path that holds quotes or
# brackets, so it is written the Windows way here.
build() {
    doc=$1 out=$2 theme=$3
    shift 3
    first=
    full=$work/src/$doc
    if command -v cygpath >/dev/null 2>&1; then full=$(cygpath -m "$full"); fi
    for input in "$doc" "$full" "$doc"; do
        "$bin" build "$input" "$@" -o "$out" </dev/null >/dev/null
        sum=$(hash "$out")
        if [ -n "$first" ] && [ "$sum" != "$first" ]; then
            echo "NOT REPRODUCIBLE: $doc" >&2
            exit 1
        fi
        first=$sum
    done
    if ! used "$out.manifest.json" "$theme"; then
        echo "WRONG THEME: $doc should use $theme" >&2
        exit 1
    fi
    "$bin" verify "$out" --rebuild </dev/null >/dev/null
}

cp -R "$examples/." "$work/src"
cd "$work/src"
# Read line by line, so that a name may hold spaces and any other character.
find . -name '*.md' | sed 's|^\./||' | LC_ALL=C sort | while IFS= read -r doc; do
    name=$(printf '%s' "${doc%.md}" | tr / -)
    theme=$(declared "$doc")
    build "$doc" "${doc%.md}.built.pdf" "$theme"
    published=$examples/${doc%.md}.pdf
    # Stress samples are built but not published.
    case $doc in stress/*) published= ;; esac
    if [ -n "$published" ] && ! cmp -s "$published" "${doc%.md}.built.pdf"; then
        echo "STALE: $published (rebuild it with: masu build ${doc} --no-manifest)" >&2
        exit 1
    fi
    echo "$first  $name"
done
for doc in features/paper.md japanese/paper.md title-rules/ruled.md; do
    for theme in academic report minimal specification; do
        name=$(printf '%s' "${doc%.md}" | tr / -)--$theme
        build "$doc" "${doc%.md}--$theme.pdf" "$theme" --theme "$theme"
        echo "$first  $name"
    done
done
cd /
rm -rf "$work"
