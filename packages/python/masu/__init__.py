"""Python API for Masu.

Every function runs the bundled ``masu`` executable, so results are
byte-identical to the command line. There is no separate Python renderer.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Mapping, Optional, Union

__version__ = "0.1.0"
__all__ = [
    "BuildResult", "CheckResult", "Diagnostic", "MasuError", "VerifyResult",
    "binary_path", "build", "check", "themes", "verify", "version",
]

StrPath = Union[str, "os.PathLike[str]"]


@dataclass(frozen=True)
class Diagnostic:
    severity: str
    code: str
    message: str
    file: Optional[str] = None
    line: Optional[int] = None
    hint: Optional[str] = None


class MasuError(Exception):
    """A command failed. ``exit_code`` follows the CLI reference."""

    def __init__(self, exit_code: int, diagnostics: list[Diagnostic]):
        self.exit_code = exit_code
        self.diagnostics = diagnostics
        super().__init__("; ".join(f"{d.code}: {d.message}" for d in diagnostics) or f"exit {exit_code}")


@dataclass(frozen=True)
class BuildResult:
    output: Path
    manifest: Optional[Path]
    pages: int
    bytes: int
    sha256: str
    warnings: list[Diagnostic] = field(default_factory=list)


@dataclass(frozen=True)
class CheckResult:
    pages: int
    warnings: list[Diagnostic] = field(default_factory=list)


@dataclass(frozen=True)
class VerifyResult:
    ok: bool
    rebuilt: bool
    checks: list[dict[str, Any]]


def binary_path() -> Path:
    """The executable to run: ``$MASU_BINARY`` or the one in this package."""
    override = os.environ.get("MASU_BINARY")
    if override:
        return Path(override)
    name = "masu.exe" if sys.platform == "win32" else "masu"
    return Path(__file__).parent / "bin" / name


def _run(args: list[str], *, stdin: Optional[str] = None, cwd: Optional[StrPath] = None,
         allow: tuple[int, ...] = (0,)) -> tuple[int, dict[str, Any]]:
    process = subprocess.run(
        # --json goes first: anything after "--" is read as a file name.
        [str(binary_path()), "--json", *args],
        input=stdin.encode() if stdin is not None else None,
        capture_output=True, cwd=cwd, check=False,
    )
    try:
        payload = json.loads(process.stdout)
    except ValueError:
        message = process.stderr.decode(errors="replace").strip() or "masu produced no result"
        raise MasuError(process.returncode, [Diagnostic("error", "crash", message)]) from None
    if process.returncode not in allow:
        raise MasuError(process.returncode, _diagnostics(payload))
    return process.returncode, payload


def _diagnostics(payload: Mapping[str, Any]) -> list[Diagnostic]:
    return [Diagnostic(**d) for d in payload.get("diagnostics", [])]


def _input_args(source: Optional[StrPath], markdown: Optional[str], theme: Optional[str],
                settings: Optional[Mapping[str, Any]], root: Optional[StrPath],
                source_date_epoch: Optional[int]) -> list[str]:
    if source is not None and markdown is not None:
        raise ValueError("pass either source or markdown, not both")
    args: list[str] = []
    if markdown is not None:
        args.append("-")
    elif source is not None:
        args += ["--", os.fspath(source)]
    options: list[str] = []
    if theme is not None:
        options.append(f"--theme={theme}")
    for key, value in (settings or {}).items():
        # JSON scalars and arrays are also valid TOML values.
        options.append(f"--set={key}={json.dumps(value, ensure_ascii=False)}")
    if root is not None:
        options.append(f"--root={os.fspath(root)}")
    if source_date_epoch is not None:
        options.append(f"--source-date-epoch={int(source_date_epoch)}")
    return options + args


def build(source: Optional[StrPath] = None, output: Optional[StrPath] = None, *,
          markdown: Optional[str] = None, theme: Optional[str] = None,
          settings: Optional[Mapping[str, Any]] = None, root: Optional[StrPath] = None,
          source_date_epoch: Optional[int] = None, manifest: bool = True,
          cwd: Optional[StrPath] = None) -> BuildResult:
    """Compile Markdown to a PDF file."""
    args = ["build"]
    if output is not None:
        args.append(f"--output={os.fspath(output)}")
    if not manifest:
        args.append("--no-manifest")
    args += _input_args(source, markdown, theme, settings, root, source_date_epoch)
    _, payload = _run(args, stdin=markdown, cwd=cwd)
    r = payload["result"]
    # Paths are relative to where the executable ran, not to this process.
    base = Path(cwd) if cwd is not None else Path()
    return BuildResult(base / r["output"], base / r["manifest"] if r["manifest"] else None,
                       r["pages"], r["bytes"], r["sha256"], _diagnostics(payload))


def check(source: Optional[StrPath] = None, *, markdown: Optional[str] = None,
          theme: Optional[str] = None, settings: Optional[Mapping[str, Any]] = None,
          root: Optional[StrPath] = None, cwd: Optional[StrPath] = None) -> CheckResult:
    """Validate a document without writing anything."""
    args = ["check", *_input_args(source, markdown, theme, settings, root, None)]
    _, payload = _run(args, stdin=markdown, cwd=cwd)
    return CheckResult(payload["result"]["pages"], _diagnostics(payload))


def verify(pdf: StrPath, *, manifest: Optional[StrPath] = None, rebuild: bool = False,
           root: Optional[StrPath] = None, cwd: Optional[StrPath] = None) -> VerifyResult:
    """Compare a PDF with its manifest. A mismatch is a result, not an exception."""
    args = ["verify"]
    if manifest is not None:
        args.append(f"--manifest={os.fspath(manifest)}")
    if rebuild:
        args.append("--rebuild")
    if root is not None:
        args.append(f"--root={os.fspath(root)}")
    args += ["--", os.fspath(pdf)]
    code, payload = _run(args, cwd=cwd, allow=(0, 3))
    result = payload["result"]
    return VerifyResult(code == 0, result["rebuilt"], result["checks"])


def themes() -> list[dict[str, str]]:
    return _run(["themes"])[1]["result"]["themes"]


def version() -> str:
    """Version of the executable that will be run."""
    out = subprocess.run([str(binary_path()), "--version"], capture_output=True, check=True)
    return out.stdout.decode().split()[-1]
