#!/bin/sh
# Install packages into clean directories and exercise them.
#
# usage: verify-packages.sh                    the ones built into dist/
#        verify-packages.sh --registry X.Y.Z   the ones PyPI and npm serve
#
# Needs Python 3.9+ and Node 20+. For dist/, the packages for this machine must
# be there; files of other platforms may be missing.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
registry=
case "${1-}" in
--registry) registry=${2:?--registry takes a version} ;;
'') ;;
*) echo "usage: $0 [--registry X.Y.Z]" >&2 && exit 2 ;;
esac
# On Windows `python3` can be the Store's stand-in.
case "$(uname -s)" in
MINGW* | MSYS* | CYGWIN*) python=python ;;
*) python=python3 ;;
esac

if [ -z "$registry" ]; then
    echo "== checksums"
    (cd dist && if command -v sha256sum >/dev/null 2>&1; then
        sha256sum --ignore-missing -c SHA256SUMS
    else shasum -a 256 --ignore-missing -c SHA256SUMS; fi)
fi

echo "== wheel"
"$python" -m venv "$work/venv"
bin=$work/venv/bin
[ -d "$bin" ] || bin=$work/venv/Scripts
if [ -z "$registry" ]; then
    "$bin/python" -m pip install --quiet --no-index --only-binary=:all: --find-links dist/python masu
else
    "$bin/python" -m pip install --quiet --no-cache-dir --only-binary=:all: \
        --index-url https://pypi.org/simple "masu==$registry"
fi
"$bin/masu" --version
(cd "$work" && "$bin/python" -m unittest discover -s "$root/packages/python/tests")

echo "== npm"
os=$(node -p 'process.platform')
cpu=$(node -p 'process.arch')
mkdir "$work/npm"
(
    cd "$work/npm"
    npm init -y >/dev/null
    if [ -z "$registry" ]; then
        npm install --offline --no-audit --no-fund --omit=optional "$root"/dist/npm/masu-[0-9]*.tgz >/dev/null
        npm install --offline --no-audit --no-fund --no-save --omit=optional \
            "$root"/dist/npm/masu-[0-9]*.tgz "$root/dist/npm/masu-$os-$cpu"-*.tgz >/dev/null
    else
        npm install --no-audit --no-fund --registry https://registry.npmjs.org "masu@$registry" >/dev/null
        # Not through a pipe, which would lose the exit status.
        npm audit signatures --registry https://registry.npmjs.org >audit.txt || { cat audit.txt && exit 1; }
        cat audit.txt
        # Signatures alone would pass for a package published without provenance.
        grep -q "verified attestation" audit.txt
    fi
    npx --no-install masu --version
)
MASU_PACKAGE="$work/npm/node_modules/masu/index.js" node --test "$root/packages/javascript/test/api.test.js"

echo "== bundle"
if [ -n "$registry" ]; then
    echo "skipped: the AI bundle is not published to a registry"
elif [ "$(uname -s)" = Linux ]; then
    "$python" -m zipfile -e dist/masu-*-ai-bundle-linux.zip "$work/bundle"
    sh "$work"/bundle/*/setup.sh
else
    echo "skipped: the bundle holds Linux executables"
fi
echo "packages verified"
