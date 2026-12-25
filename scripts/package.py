#!/usr/bin/env python3
"""Turn prebuilt executables into release archives, wheels and npm tarballs.

usage: package.py [--bin-dir dist/bin] [--out dist]

Executables are read from <bin-dir>/masu-<target>[.exe]. Only targets that
are present are packaged. Archives are deterministic: fixed times, owners and
ordering, so the same inputs give the same bytes.
"""
import argparse
import base64
import gzip
import hashlib
import io
import json
import os
import shutil
import tarfile
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VERSION = "0.1.0"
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

Entry = tuple[str, bytes, int]  # name, content, unix mode


def text(path: Path) -> bytes:
    return path.read_bytes().replace(b"\r\n", b"\n")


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
    info = f"masu-{VERSION}.dist-info"
    entries: list[Entry] = [
        (f"masu/{name}", text(package / "masu" / name), 0o644)
        for name in ("__init__.py", "__main__.py", "py.typed")
    ]
    entries.append((f"masu/bin/{exe}", binary, 0o755))
    metadata = (
        "Metadata-Version: 2.4\nName: masu\n"
        f"Version: {VERSION}\n"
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
    write_zip(out / f"masu-{VERSION}-py3-none-{tag}.whl", entries)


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
    args = parser.parse_args()
    notices = text(ROOT / "dist/THIRD_PARTY_LICENSES")
    for sub in ("release", "python", "npm"):
        shutil.rmtree(args.out / sub, ignore_errors=True)
        (args.out / sub).mkdir(parents=True)

    def executable(target: str) -> Path:
        return args.bin_dir / f"masu-{target}{'.exe' if 'windows' in target else ''}"

    present = [target for target in TARGETS if executable(target).exists()]
    # Windows targets of different toolchains share a wheel and an npm package
    # name; the last one listed provides them.
    provides = {TARGETS[target][0]: target for target in present}

    def one(target: str) -> None:
        tag, os_name, cpu = TARGETS[target]
        exe = "masu.exe" if "windows" in target else "masu"
        binary = executable(target).read_bytes()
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
