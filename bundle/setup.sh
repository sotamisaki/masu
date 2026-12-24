#!/bin/sh
# Verify the bundle, then print the path of a runnable Masu on the last line.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"

if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c SHA256SUMS >/dev/null
else
    shasum -a 256 -c SHA256SUMS >/dev/null
fi
echo "checksums: ok"

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64 | Linux-amd64) bin=bin/masu-linux-x86_64 ;;
    Linux-aarch64 | Linux-arm64) bin=bin/masu-linux-aarch64 ;;
    *) echo "this bundle contains Linux x86_64 and aarch64 executables only" >&2; exit 1 ;;
esac
[ -f "$bin" ] || { echo "$bin is not in this bundle" >&2; exit 1; }

run=$here/$bin
chmod +x "$run" 2>/dev/null || true
if ! "$run" --version >/dev/null 2>&1; then
    dir=$(mktemp -d "${TMPDIR:-/tmp}/masu.XXXXXX")
    cp "$run" "$dir/masu"
    chmod +x "$dir/masu"
    run=$dir/masu
fi
"$run" doctor
echo "$run"
