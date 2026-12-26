#!/bin/sh
# Rebuild the published PDF beside every example, except the stress samples.
#
# usage: examples.sh <masu>
set -eu
directory=$(cd "$(dirname "$1")" && pwd)
bin=$directory/$(basename "$1")
[ -x "$bin" ] || { echo "not an executable: $1" >&2; exit 2; }
python=python3
"$python" -c '' >/dev/null 2>&1 || python=python
jobs=$("$python" "$(dirname "$0")/jobs.py")
list=$(mktemp)
trap 'rm -f "$list"' EXIT
cd "$(dirname "$0")/../examples"
unset SOURCE_DATE_EPOCH
find . -name '*.md' ! -path './stress/*' | sed 's|^\./||' | LC_ALL=C sort >"$list"
tr '\n' '\0' <"$list" | xargs -0 -n 1 -P "$jobs" sh -c \
    '"$0" build "$1" -o "${1%.md}.pdf" --no-manifest >/dev/null' "$bin"
cat "$list"
