#!/usr/bin/env python3
"""Build the portable AI bundle from the Linux executables in dist/bin.

usage: bundle.py   (writes dist/masu-<version>-ai-bundle-linux.zip)
"""
import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from package import ROOT, VERSION, text, write_zip  # noqa: E402


def main() -> None:
    prefix = f"masu-{VERSION}"
    files: list[tuple[str, bytes, int]] = []
    for arch in ("x86_64", "aarch64"):
        path = ROOT / f"dist/bin/masu-{arch}-unknown-linux-musl"
        if path.exists():
            files.append((f"bin/masu-linux-{arch}", path.read_bytes(), 0o755))
    if not any(name.endswith("x86_64") for name, _, _ in files):
        raise SystemExit("the Linux x86_64 executable is required")
    files += [
        ("START_HERE.md", text(ROOT / "bundle/START_HERE.md"), 0o644),
        ("setup.sh", text(ROOT / "bundle/setup.sh"), 0o755),
        ("LICENSE", text(ROOT / "LICENSE"), 0o644),
        ("THIRD_PARTY_LICENSES", text(ROOT / "dist/THIRD_PARTY_LICENSES"), 0o644),
        ("skills/masu/SKILL.md", text(ROOT / "skills/masu/SKILL.md"), 0o644),
    ]
    for directory in ("docs", "examples", "crates/masu/themes"):
        for path in sorted((ROOT / directory).rglob("*")):
            if path.is_file() and path.suffix in {".md", ".typ", ".toml", ".bib", ".svg"}:
                name = path.relative_to(ROOT).as_posix().removeprefix("crates/masu/")
                files.append((name, text(path), 0o644))
    sums = "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n" for name, data, _ in sorted(files))
    files.append(("SHA256SUMS", sums.encode(), 0o644))
    out = ROOT / f"dist/{prefix}-ai-bundle-linux.zip"
    write_zip(out, [(f"{prefix}/{name}", data, mode) for name, data, mode in files])
    digest = hashlib.sha256(out.read_bytes()).hexdigest()
    listing = ROOT / "dist/SHA256SUMS"
    if listing.exists():
        kept = [line for line in listing.read_text(encoding="utf-8").splitlines() if not line.endswith(out.name)]
        listing.write_text("".join(f"{line}\n" for line in [*kept, f"{digest}  {out.name}"]), encoding="utf-8")
    print(f"{out} {out.stat().st_size} bytes sha256 {digest}")


if __name__ == "__main__":
    main()
