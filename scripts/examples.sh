#!/bin/sh
# Rebuild the published PDF beside every example, except the stress samples.
#
# usage: examples.sh <masu>
set -eu
bin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
jobs=$(sh "$(dirname "$0")/jobs.sh")
list=$(mktemp)
trap 'rm -f "$list"' EXIT
cd "$(dirname "$0")/../examples"
unset SOURCE_DATE_EPOCH
find . -name '*.md' ! -path './stress/*' | sed 's|^\./||' | LC_ALL=C sort >"$list"
tr '\n' '\0' <"$list" | xargs -0 -n 1 -P "$jobs" sh -c \
    '"$0" build "$1" -o "${1%.md}.pdf" --no-manifest >/dev/null' "$bin"
cat "$list"
