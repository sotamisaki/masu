#!/usr/bin/env python3
"""The version of Masu: where it is written and what it means to each registry.

usage: version.py                     print it
       version.py check [--tag vX]    every copy agrees; with --tag, ready to release
       version.py set X [--date D]    write X everywhere; D dates its changelog entry
       version.py notes               the changelog entry of the current version

`[workspace.package] version` in Cargo.toml is the source. The other copies
exist because their tools cannot read it; `set` writes them and `check` fails
when one differs.

A version is X.Y.Z or X.Y.Z-(alpha|beta|rc).N: SemVer that PyPI can also spell.
"""
import argparse
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = r"(?:0|[1-9]\d*)"
VERSION = re.compile(rf"({NUMBER})\.({NUMBER})\.({NUMBER})(?:-(alpha|beta|rc)\.({NUMBER}))?")
PLATFORMS = ("darwin-arm64", "darwin-x64", "linux-arm64", "linux-x64", "win32-arm64", "win32-x64")
CRATES = ("masu", "masu-cli")


class Invalid(SystemExit):
    def __init__(self, message: str):
        super().__init__(f"version: {message}")


def parse(version: str) -> tuple[int, int, int, str | None, int]:
    match = VERSION.fullmatch(version)
    if not match:
        raise Invalid(f"{version!r} is not X.Y.Z or X.Y.Z-(alpha|beta|rc).N")
    major, minor, patch, stage, number = match.groups()
    return int(major), int(minor), int(patch), stage, int(number or 0)


def pep440(version: str) -> str:
    """The same version as PyPI and wheel file names spell it."""
    major, minor, patch, stage, number = parse(version)
    suffix = "" if stage is None else {"alpha": "a", "beta": "b", "rc": "rc"}[stage] + str(number)
    return f"{major}.{minor}.{patch}{suffix}"


def precedence(version: str) -> tuple:
    major, minor, patch, stage, number = parse(version)
    return major, minor, patch, {"alpha": 0, "beta": 1, "rc": 2, None: 3}[stage], number


def dist_tag(version: str, latest: str | None) -> str:
    """The npm dist-tag to publish under, given what `latest` points at now.

    A pre-release never takes `latest`, and neither does a fix to an older line.
    """
    major, minor, _, stage, _ = parse(version)
    if stage:
        return stage
    # What npm leaves in place of a package that was only staged is no release.
    if latest is None or not VERSION.fullmatch(latest) or precedence(version) >= precedence(latest):
        return "latest"
    return f"release-{major}.{minor}"


def current(root: Path = ROOT) -> str:
    with open(root / "Cargo.toml", "rb") as f:
        version = tomllib.load(f)["workspace"]["package"]["version"]
    parse(version)
    return version


def copies(root: Path = ROOT) -> dict[str, str | None]:
    """Every other place the version is written, with what it says."""
    def toml(path: str) -> dict:
        with open(root / path, "rb") as f:
            return tomllib.load(f)

    package = json.loads((root / "packages/javascript/package.json").read_text(encoding="utf-8"))
    python = (root / "packages/python/masu/__init__.py").read_text(encoding="utf-8")
    declared = re.search(r'(?m)^__version__ = "([^"]*)"$', python)
    locked = {p["name"]: p["version"] for p in toml("Cargo.lock")["package"] if p["name"] in CRATES}
    found = {
        "crates/masu-cli/Cargo.toml (masu)": toml("crates/masu-cli/Cargo.toml")["dependencies"]["masu"].get("version"),
        "packages/javascript/package.json": package.get("version"),
        "packages/python/masu/__init__.py": declared and declared[1],
    }
    found |= {f"Cargo.lock ({name})": locked.get(name) for name in CRATES}
    optional = package.get("optionalDependencies", {})
    for name in sorted({f"masu-{p}" for p in PLATFORMS} | set(optional)):
        found[f"package.json optionalDependencies.{name}"] = optional.get(name)
    return found


def entry(version: str, root: Path = ROOT) -> tuple[str, str]:
    """(heading suffix, body) of the changelog entry for `version`."""
    text = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    match = re.search(rf"(?ms)^## {re.escape(version)}([^\n]*)\n(.*?)(?=^## |\Z)", text)
    # "## 1.0.0-rc.1" is not the entry of 1.0.0.
    if not match or (match[1] and not match[1].startswith(" ")):
        raise Invalid(f"CHANGELOG.md has no '## {version}' entry")
    return match[1].strip(), match[2].strip()


def check(tag: str | None = None, root: Path = ROOT) -> str:
    version = current(root)
    wrong = [f"{where} says {value}" for where, value in copies(root).items() if value != version]
    if wrong:
        raise Invalid(f"Cargo.toml says {version}, but " + "; ".join(wrong)
                      + f". Run: python3 scripts/version.py set {version}")
    if tag is not None:
        if tag != f"v{version}":
            raise Invalid(f"tag {tag!r} does not match version {version}; expected v{version}")
        heading, body = entry(version, root)
        if not re.fullmatch(r"- \d{4}-\d{2}-\d{2}", heading):
            raise Invalid(f"date the CHANGELOG.md entry: '## {version} - YYYY-MM-DD', not '{heading}'")
        if not body:
            raise Invalid(f"the CHANGELOG.md entry of {version} is empty")
    return version


def set_version(version: str, date: str | None = None, root: Path = ROOT) -> None:
    parse(version)
    if date is not None and not re.fullmatch(r"\d{4}-\d{2}-\d{2}", date):
        raise Invalid(f"--date takes YYYY-MM-DD, not {date!r}")

    def replace(path: str, pattern: str, new: str, count: int = 1) -> None:
        file = root / path
        text, made = re.subn(pattern, rf"\g<1>{new}\g<2>", file.read_bytes().decode("utf-8"))
        if made != count:
            raise Invalid(f"expected {count} version(s) in {path}, found {made}")
        file.write_bytes(text.encode("utf-8"))

    old = current(root)
    replace("Cargo.toml", r'(?ms)(^\[workspace\.package\]\n(?:(?!^\[).)*?^version = ")[^"]*(")', version)
    replace("crates/masu-cli/Cargo.toml", r'(?m)^(masu = \{[^\n}]*?version = ")[^"]*(")', version)
    replace("packages/python/masu/__init__.py", r'(?m)^(__version__ = ")[^"]*(")', version)
    replace("packages/javascript/package.json", r'(?m)^(  "version": ")[^"]*(")', version)
    replace("packages/javascript/package.json", r'("masu-(?:darwin|linux|win32)-[a-z0-9]+": ")[^"]*(")',
            version, len(PLATFORMS))
    # Only Masu's own entries: the locked dependencies must stay as they are.
    replace("Cargo.lock", r'(name = "masu(?:-cli)?"\nversion = ")[^"]*(")', version, len(CRATES))
    changelog = root / "CHANGELOG.md"
    text = changelog.read_bytes().decode("utf-8")
    if date is not None:
        heading = rf"(?m)^## (?:{re.escape(version)}(?: [^\n]*)?|Unreleased)$"
        text, made = re.subn(heading, f"## {version} - {date}", text, count=1)
        if not made:
            raise Invalid(f"CHANGELOG.md has no '## {version}' or '## Unreleased' entry to date")
        changelog.write_bytes(text.encode("utf-8"))
    print(f"{old} -> {version}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command")
    commands.add_parser("check").add_argument("--tag")
    write = commands.add_parser("set")
    write.add_argument("version")
    write.add_argument("--date")
    commands.add_parser("notes")
    args = parser.parse_args()
    if args.command == "check":
        print(f"version {check(args.tag)}: all copies agree")
    elif args.command == "set":
        set_version(args.version, args.date)
        # Cargo reads the edited lock file back and fails if it does not fit.
        subprocess.run(["cargo", "metadata", "--locked", "--offline", "--format-version", "1"],
                       cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    elif args.command == "notes":
        print(entry(current())[1])
    else:
        print(current())


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
