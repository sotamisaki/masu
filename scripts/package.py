#!/usr/bin/env python3
"""Turn prebuilt executables into release archives, wheels and npm tarballs.

usage: package.py [--bin-dir dist/bin] [--out dist] [--require-all]

<out>/THIRD_PARTY_LICENSES, written by licenses.py, goes into every package.
Executables are read from <bin-dir>/masu-<target>[.exe]. Only targets that
are present are packaged; --require-all, which CI and releases use, fails
unless all six released targets are there and are what their names say.
Archives are deterministic: fixed times, owners and ordering, so the same
inputs give the same bytes.
"""
import argparse
import base64
import gzip
import hashlib
import io
import json
import os
import shutil
import sys
import tarfile
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import version  # noqa: E402

ROOT = version.ROOT
VERSION = version.current()
EPOCH = int(os.environ.get("SOURCE_DATE_EPOCH", "315532800"))  # 1980-01-01, the ZIP minimum

# target -> (wheel platform tag, npm os, npm cpu)
TARGETS = {
    "x86_64-unknown-linux-musl": ("manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_1_x86_64", "linux", "x64"),
    "aarch64-unknown-linux-musl": ("manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_1_aarch64", "linux", "arm64"),
    "x86_64-apple-darwin": ("macosx_10_12_x86_64", "darwin", "x64"),
    "aarch64-apple-darwin": ("macosx_11_0_arm64", "darwin", "arm64"),
    "x86_64-pc-windows-msvc": ("win_amd64", "win32", "x64"),
    "x86_64-pc-windows-gnu": ("win_amd64", "win32", "x64"),
    "x86_64-pc-windows-gnullvm": ("win_amd64", "win32", "x64"),
    "aarch64-pc-windows-msvc": ("win_arm64", "win32", "arm64"),
    "aarch64-pc-windows-gnullvm": ("win_arm64", "win32", "arm64"),
}

# The targets of a release: one per wheel and npm platform package.
RELEASE = (
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
)

Entry = tuple[str, bytes, int]  # name, content, unix mode


def text(path: Path) -> bytes:
    return path.read_bytes().replace(b"\r\n", b"\n")


def executable_path(bin_dir: Path, target: str) -> Path:
    return bin_dir / f"masu-{target}{'.exe' if 'windows' in target else ''}"


def built_for(binary: bytes) -> str | None:
    """The system and processor an executable's header names."""
    if binary[:4] == b"\x7fELF" and len(binary) > 20:
        cpu = {0x3E: "x64", 0xB7: "arm64"}.get(int.from_bytes(binary[18:20], "little"))
        return cpu and f"linux-{cpu}"
    if binary[:4] == b"\xcf\xfa\xed\xfe":
        cpu = {0x01000007: "x64", 0x0100000C: "arm64"}.get(int.from_bytes(binary[4:8], "little"))
        return cpu and f"darwin-{cpu}"
    if binary[:2] == b"MZ" and len(binary) > 64:
        at = int.from_bytes(binary[60:64], "little")
        if binary[at:at + 4] == b"PE\0\0":
            cpu = {0x8664: "x64", 0xAA64: "arm64"}.get(int.from_bytes(binary[at + 4:at + 6], "little"))
            return cpu and f"win32-{cpu}"
    return None


def require_all(bin_dir: Path, targets: tuple[str, ...] = RELEASE) -> None:
    wrong = []
    for target in targets:
        path = executable_path(bin_dir, target)
        if not path.is_file():
            wrong.append(f"{path.name} is missing")
            continue
        _, os_name, cpu = TARGETS[target]
        found = built_for(path.read_bytes())
        if found != f"{os_name}-{cpu}":
            wrong.append(f"{path.name} is not a {os_name} {cpu} executable (found {found or 'something else'})")
    if wrong:
        raise SystemExit("incomplete set of executables: " + "; ".join(wrong))


def write_tar(path: Path, entries: list[Entry]) -> None:
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        for name, data, mode in sorted(entries):
            info = tarfile.TarInfo(name)
            info.size, info.mode, info.mtime = len(data), mode, EPOCH
            tar.addfile(info, io.BytesIO(data))
    with open(path, "wb") as f, gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0) as gz:
        gz.write(raw.getvalue())


def write_zip(path: Path, entries: list[Entry]) -> None:
    import time
    stamp = time.gmtime(max(EPOCH, 315532800))[:6]
    with zipfile.ZipFile(path, "w") as z:
        for name, data, mode in sorted(entries):
            info = zipfile.ZipInfo(name, date_time=stamp)
            info.create_system = 3
            info.external_attr = (0o100000 | mode) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data, compresslevel=9)


def archive(out: Path, target: str, exe: str, binary: bytes, notices: bytes) -> None:
    prefix = f"masu-{VERSION}-{target}"
    entries = [
        (f"{prefix}/{exe}", binary, 0o755),
        (f"{prefix}/LICENSE", text(ROOT / "LICENSE"), 0o644),
        (f"{prefix}/README.md", text(ROOT / "README.md"), 0o644),
        (f"{prefix}/THIRD_PARTY_LICENSES", notices, 0o644),
    ]
    if "windows" in target:
        write_zip(out / f"{prefix}.zip", entries)
    else:
        write_tar(out / f"{prefix}.tar.gz", entries)


def wheel(out: Path, tag: str, exe: str, binary: bytes, notices: bytes) -> None:
    package = ROOT / "packages/python"
    release = version.pep440(VERSION)
    info = f"masu-{release}.dist-info"
    entries: list[Entry] = [
        (f"masu/{name}", text(package / "masu" / name), 0o644)
        for name in ("__init__.py", "__main__.py", "py.typed")
    ]
    entries.append((f"masu/bin/{exe}", binary, 0o755))
    metadata = (
        "Metadata-Version: 2.4\nName: masu\n"
        f"Version: {release}\n"
        "Summary: A portable, reproducible document compiler for humans and AI agents.\n"
        "License-Expression: MIT\nLicense-File: LICENSE\nLicense-File: THIRD_PARTY_LICENSES\n"
        "Requires-Python: >=3.9\n"
        "Project-URL: Repository, https://github.com/sotamisaki/masu\n"
        "Description-Content-Type: text/markdown\n\n"
    ).encode() + text(package / "README.md")
    tags = "".join(f"Tag: py3-none-{t}\n" for t in tag.split("."))
    entries += [
        (f"{info}/METADATA", metadata, 0o644),
        (f"{info}/WHEEL", f"Wheel-Version: 1.0\nGenerator: masu-package\nRoot-Is-Purelib: false\n{tags}".encode(), 0o644),
        (f"{info}/entry_points.txt", b"[console_scripts]\nmasu = masu.__main__:main\n", 0o644),
        (f"{info}/licenses/LICENSE", text(ROOT / "LICENSE"), 0o644),
        (f"{info}/licenses/THIRD_PARTY_LICENSES", notices, 0o644),
    ]
    record = "".join(
        f"{name},sha256={base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b'=').decode()},{len(data)}\n"
        for name, data, _ in sorted(entries)
    ) + f"{info}/RECORD,,\n"
    entries.append((f"{info}/RECORD", record.encode(), 0o644))
    write_zip(out / f"masu-{release}-py3-none-{tag}.whl", entries)


def npm_platform(out: Path, os_name: str, cpu: str, exe: str, binary: bytes, notices: bytes) -> None:
    name = f"masu-{os_name}-{cpu}"
    manifest = {
        "name": name,
        "version": VERSION,
        "description": f"Masu executable for {os_name} {cpu}",
        "license": "MIT",
        "repository": {"type": "git", "url": "git+https://github.com/sotamisaki/masu.git"},
        "os": [os_name],
        "cpu": [cpu],
        "files": ["bin", "THIRD_PARTY_LICENSES"],
    }
    write_tar(out / f"{name}-{VERSION}.tgz", [
        ("package/package.json", (json.dumps(manifest, indent=2) + "\n").encode(), 0o644),
        (f"package/bin/{exe}", binary, 0o755),
        ("package/LICENSE", text(ROOT / "LICENSE"), 0o644),
        ("package/THIRD_PARTY_LICENSES", notices, 0o644),
    ])


def npm_main(out: Path) -> None:
    package = ROOT / "packages/javascript"
    names = ["package.json", "index.js", "index.d.ts", "README.md", "LICENSE", "bin/masu.js"]
    write_tar(out / f"masu-{VERSION}.tgz", [
        (f"package/{n}", text(package / n), 0o755 if n.startswith("bin/") else 0o644) for n in names
    ])


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--bin-dir", type=Path, default=ROOT / "dist/bin")
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--require-all", action="store_true")
    args = parser.parse_args()
    # A version that one package spells differently would only show after upload.
    version.check()
    if args.require_all:
        require_all(args.bin_dir)
    notices = text(args.out / "THIRD_PARTY_LICENSES")
    for sub in ("release", "python", "npm"):
        shutil.rmtree(args.out / sub, ignore_errors=True)
        (args.out / sub).mkdir(parents=True)

    targets = RELEASE if args.require_all else TARGETS
    present = [target for target in targets if executable_path(args.bin_dir, target).exists()]
    # Windows targets of different toolchains share a wheel and an npm package
    # name; the last one listed provides them.
    provides = {TARGETS[target][0]: target for target in present}

    def one(target: str) -> None:
        tag, os_name, cpu = TARGETS[target]
        exe = "masu.exe" if "windows" in target else "masu"
        binary = executable_path(args.bin_dir, target).read_bytes()
        archive(args.out / "release", target, exe, binary, notices)
        if provides[tag] == target:
            wheel(args.out / "python", tag, exe, binary, notices)
            npm_platform(args.out / "npm", os_name, cpu, exe, binary, notices)

    # Compression is nearly all of the work and each file stands alone, so the
    # targets are packed side by side; zlib releases the interpreter lock.
    with ThreadPoolExecutor(max_workers=min(6, os.cpu_count() or 1)) as pool:
        list(pool.map(one, present))
    packaged = present
    if not packaged:
        raise SystemExit(f"no executables found in {args.bin_dir}")
    npm_main(args.out / "npm")
    sums = [
        f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.relative_to(args.out).as_posix()}\n"
        for sub in ("release", "python", "npm")
        for p in sorted((args.out / sub).iterdir())
    ]
    (args.out / "SHA256SUMS").write_text("".join(sums), encoding="utf-8")
    print("packaged:", ", ".join(packaged))


if __name__ == "__main__":
    main()
