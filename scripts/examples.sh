#!/bin/sh
# Rebuild the published PDF beside every example, except the stress samples.
#
# usage: examples.sh <masu>
set -eu
bin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(dirname "$0")/../examples"
unset SOURCE_DATE_EPOCH
find . -name '*.md' ! -path './stress/*' | LC_ALL=C sort | while read -r doc; do
    "$bin" build "${doc#./}" -o "${doc%.md}.pdf" --no-manifest >/dev/null
    echo "${doc#./}"
done
