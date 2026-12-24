#!/bin/sh
# Install the built packages into clean directories and exercise them.
# Needs dist/ from package.py and bundle.py, Python 3.9+, Node 20+ and a binary
# for this machine's platform in dist/.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

echo "== checksums"
(cd dist && if command -v sha256sum >/dev/null 2>&1; then sha256sum -c SHA256SUMS; else shasum -a 256 -c SHA256SUMS; fi)

echo "== wheel"
python3 -m venv "$work/venv"
"$work/venv/bin/python" -m pip install --quiet --no-index --only-binary=:all: --find-links dist/python masu
"$work/venv/bin/masu" --version
(cd "$work" && "$work/venv/bin/python" -m unittest discover -s "$root/packages/python/tests")

echo "== npm"
os=$(node -p 'process.platform')
cpu=$(node -p 'process.arch')
mkdir "$work/npm"
(cd "$work/npm" && npm init -y >/dev/null &&
    npm install --offline --no-audit --no-fund --omit=optional "$root"/dist/npm/masu-[0-9]*.tgz >/dev/null &&
    npm install --offline --no-audit --no-fund --no-save --omit=optional \
        "$root"/dist/npm/masu-[0-9]*.tgz "$root/dist/npm/masu-$os-$cpu"-*.tgz >/dev/null &&
    npx --no-install masu --version)
MASU_PACKAGE="$work/npm/node_modules/masu/index.js" node --test "$root/packages/javascript/test/api.test.js"

echo "== bundle"
if [ "$(uname -s)" = Linux ]; then
    python3 -m zipfile -e dist/masu-*-ai-bundle-linux.zip "$work/bundle"
    sh "$work"/bundle/*/setup.sh
else
    echo "skipped: the bundle holds Linux executables"
fi
echo "packages verified"
