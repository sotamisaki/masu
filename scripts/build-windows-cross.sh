#!/bin/sh
# Cross-compile the Windows executables from macOS or Linux with cargo-zigbuild.
# This proves they link, not that they run: CI builds and tests Windows natively.
#
# usage: build-windows-cross.sh   (needs cargo-zigbuild and `python -m ziglang`)
set -eu
cd "$(dirname "$0")/.."
libs=$(pwd)/target/winlibs
mkdir -p dist/bin
for pair in x86_64:i386:x86-64 aarch64:arm64; do
    arch=${pair%%:*}
    machine=${pair#*:}
    target=$arch-pc-windows-gnullvm
    # zig ships no import library for the WaitOnAddress API set.
    mkdir -p "$libs/$arch"
    printf 'LIBRARY api-ms-win-core-synch-l1-2-0.dll\nEXPORTS\nWaitOnAddress\nWakeByAddressAll\nWakeByAddressSingle\n' \
        >"$libs/$arch/synchronization.def"
    python3 -m ziglang dlltool -m "$machine" -d "$libs/$arch/synchronization.def" -l "$libs/$arch/libsynchronization.a"
    RUSTFLAGS="-L native=$libs/$arch -C link-arg=-lunwind" cargo zigbuild --release --locked -p masu-cli --target "$target"
    cp "target/$target/release/masu.exe" "dist/bin/masu-$target.exe"
done
