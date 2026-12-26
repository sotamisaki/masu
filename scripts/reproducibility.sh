#!/bin/sh
# Build every example with the theme listed in themes.tsv and print one SHA-256 per
# document. Each is built three times and rebuilt by `verify`; any difference is
# a failure, as is a theme other than the one asked for, or a published PDF
# that no longer matches its source. A few documents are also built with every
# built-in theme named on the command line. Every run works in a new directory
# inside <work-dir>, so nothing is left over from an earlier one.
#
# Documents are checked side by side, each build a process of its own; set
# MASU_JOBS to choose how many. The hashes are printed in a fixed order.
#
# usage: reproducibility.sh <masu> <examples-dir> <work-dir>
set -eu
self=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
themes=$(dirname "$self")/themes.tsv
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
        # An empty sum three times over would look like three equal builds.
        [ -n "$sum" ] || { echo "NOT HASHED: $doc" >&2; exit 1; }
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

# One document with one theme: what a job does. Everything it says is kept in
# files named after its number, to be shown in order.
# job <number> <name> <document> <output> <theme> <published or -> [option...]
job() {
    number=$1 name=$2 doc=$3 out=$4 theme=$5 published=$6
    shift 6
    build "$doc" "$out" "$theme" "$@"
    if [ "$published" != - ] && ! cmp -s "$published" "$out"; then
        echo "STALE: $published (rebuild it with: masu build ${doc} --no-manifest)" >&2
        exit 1
    fi
    echo "$first  $name" >"$work/results/$number"
}

if [ "${1:-}" = --job ]; then
    bin=$2 examples=$3 work=$4
    # The rest is one line of the job list, its fields parted by tabs.
    old_ifs=$IFS
    IFS=$(printf '\t')
    set -f
    # shellcheck disable=SC2086
    set -- $5
    set +f
    IFS=$old_ifs
    cd "$work/src"
    # Not run as a condition: the shell would then ignore `set -e` inside, and
    # a build or a verify that failed would pass unnoticed.
    set +e
    (
        set -e
        job "$@"
    ) 2>"$work/results/$1.log"
    status=$?
    [ "$status" -eq 0 ] || echo "failed: $2" >>"$work/results/$1.log"
    exit "$status"
fi

bin=$1
examples=$(cd "$2" && pwd)
mkdir -p "$3"
work=$(cd "$3" && mktemp -d "$(pwd)/run.XXXXXX")
mkdir "$work/results"
cp -R "$examples/." "$work/src"
cd "$work/src"
number=1000
# add <name> <document> <output> <theme> <published or -> [option...]
add() {
    number=$((number + 1))
    printf '%s' "$number" >>"$work/jobs"
    printf '\t%s' "$@" >>"$work/jobs"
    printf '\n' >>"$work/jobs"
}
# Read line by line, so that a name may hold spaces and any other character.
find . -name '*.md' | sed 's|^\./||' | LC_ALL=C sort >"$work/documents"
while IFS= read -r doc; do
    name=$(printf '%s' "${doc%.md}" | tr / -)
    theme=$(declared "$doc")
    published=$examples/${doc%.md}.pdf
    # Stress samples are built but not published.
    case $doc in stress/*) published=- ;; esac
    add "$name" "$doc" "${doc%.md}.built.pdf" "$theme" "$published"
done <"$work/documents"
for doc in features/paper.md japanese/paper.md title-rules/ruled.md; do
    for theme in academic report minimal specification; do
        name=$(printf '%s' "${doc%.md}" | tr / -)--$theme
        add "$name" "$doc" "${doc%.md}--$theme.pdf" "$theme" - --theme "$theme"
    done
done
parallel=$("$python" "$(dirname "$self")/jobs.py")
status=0
tr '\n' '\0' <"$work/jobs" |
    xargs -0 -n 1 -P "$parallel" sh "$self" --job "$bin" "$examples" "$work" ||
    status=1
cat "$work"/results/*.log >&2 2>/dev/null || true
if [ "$status" -ne 0 ] || [ "$(ls "$work"/results/*[0-9] | wc -l)" -ne "$(wc -l <"$work/jobs")" ]; then
    echo "reproducibility check failed" >&2
    exit 1
fi
cat "$work"/results/*[0-9]
cd /
rm -rf "$work"
