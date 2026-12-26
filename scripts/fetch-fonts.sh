#!/bin/sh
# Download the bundled fonts from pinned upstream commits and verify them.
# Network access is needed only here, at build time; never when Masu runs.
set -eu
cd "$(dirname "$0")/../assets"
mkdir -p fonts
cjk=https://raw.githubusercontent.com/notofonts/noto-cjk
serif=$cjk/9b0f1436e455d902de067a2501422e5dc71ad16b/Serif/SubsetOTF/JP
sans=$cjk/523d033d6cb47f4a80c58a35753646f5c3608a78/Sans/SubsetOTF/JP
ss=https://raw.githubusercontent.com/adobe-fonts/source-sans/3.052R/OTF

# The host now and then answers 503 for minutes, above all when several jobs ask
# at once, so it is asked again for up to five minutes. A file takes its name
# only once it has arrived whole.
get() {
    [ -f "fonts/$1" ] && return
    echo "fetching $1" >&2
    curl --proto '=https' -sSfL --retry 8 --retry-max-time 300 --retry-connrefused \
        -o "fonts/$1.part" "$2/$1" || { echo "could not fetch $2/$1" >&2; exit 1; }
    mv "fonts/$1.part" "fonts/$1"
}
get NotoSerifJP-Regular.otf "$serif"
get NotoSerifJP-Bold.otf "$serif"
get NotoSansJP-Regular.otf "$sans"
get NotoSansJP-Bold.otf "$sans"
for style in Regular Bold It BoldIt; do get "SourceSans3-$style.otf" "$ss"; done

cd fonts
if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c ../fonts.sha256
else
    shasum -a 256 -c ../fonts.sha256
fi
