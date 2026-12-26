#!/usr/bin/env python3
"""Time how long documents, builds and checks take on this machine.

usage: bench.py <masu> [--runs N] [--full] [--jobs LIST] [--json FILE]

Prints medians, and writes the same figures as JSON when asked. Without
`--full` it times the four academic papers, check, clippy, the tests and the
layout and reproducibility checks. `--full` adds builds from nothing, the
release build, `check.sh` and each number of jobs in `--jobs`; it takes many
minutes. Builds from nothing go to a directory of their own, so the cache in
`target` is left alone.

`sh scripts/dev.sh bench` runs it on the development build; name a release
build in MASU to time what is distributed.

Timings depend on the machine and on what else it is doing: compare only
figures taken one after the other. Peak memory is that of the largest process
(not available on Windows).
"""
import argparse
import importlib.util
import json
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAPERS = ("english-single", "english-double", "japanese-single", "japanese-double")


def once(command, environment):
    """(seconds, peak bytes or None, stderr) of one run."""
    with tempfile.TemporaryFile("w+", encoding="utf-8", errors="replace") as errors:
        start = time.perf_counter()
        process = subprocess.Popen(
            command, cwd=ROOT, env=os.environ | environment, stdout=subprocess.DEVNULL, stderr=errors
        )
        peak = None
        if hasattr(os, "wait4"):
            _, status, usage = os.wait4(process.pid, 0)
            process.returncode = os.waitstatus_to_exitcode(status)
            peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
        else:
            process.wait()
        seconds = time.perf_counter() - start
        errors.seek(0)
        text = errors.read()
    if process.returncode:
        sys.exit(f"{' '.join(map(str, command))} failed:\n{text[-3000:]}")
    return seconds, peak, text


class Report:
    def __init__(self):
        self.entries = []

    def time(self, name, command, runs, before=None, **environment):
        results = []
        for _ in range(runs):
            if before:
                before()
            results.append(once(command, environment))
        seconds = [r[0] for r in results]
        peaks = [r[1] for r in results if r[1]]
        entry = {"name": name, "seconds": statistics.median(seconds), "runs": [round(s, 3) for s in seconds]}
        if peaks:
            entry["peak_bytes"] = max(peaks)
        traced = re.findall(r"masu-trace: layouts=(\d+) balancing=(\d+)", results[-1][2])
        if traced and "MASU_TRACE" in environment:
            entry["layouts"] = sum(int(a) for a, _ in traced)
            entry["balancing_probes"] = sum(int(b) for _, b in traced)
        self.entries.append(entry)
        extra = f"  {entry['peak_bytes'] / 2**20:6.0f} MB" if peaks else ""
        if "layouts" in entry:
            extra += f"  {entry['layouts']} layouts, {entry['balancing_probes']} to balance"
        print(f"{entry['seconds']:9.3f}  {name}{extra}", flush=True)


def touch():
    """What an edit to the engine costs: the time of its file is moved on."""
    os.utime(ROOT / "crates/masu/src/lib.rs")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("masu")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--jobs", default="1,2,4,8", help="job counts to compare with --full")
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    # The layout checks are timed with this Python: say so now, not minutes in.
    if not importlib.util.find_spec("pypdfium2"):
        sys.exit("pypdfium2 is missing: run `sh scripts/dev.sh bench`, which has it")
    masu = str(Path(args.masu).resolve())
    load = os.getloadavg()[0] if hasattr(os, "getloadavg") else None
    machine = {
        "system": platform.system(), "machine": platform.machine(), "processors": os.cpu_count(),
        "load_at_start": load, "runs": args.runs, "executable": masu,
        "rustc": subprocess.run(["rustc", "--version"], cwd=ROOT, capture_output=True, text=True).stdout.strip(),
    }
    print(", ".join(f"{k} {v}" for k, v in machine.items()))
    report = Report()
    repro = ["sh", "scripts/reproducibility.sh", masu, "examples"]
    layout = [sys.executable, "scripts/layout-check.py", masu]
    cargo = ["cargo", "--quiet"]
    with tempfile.TemporaryDirectory() as work:
        for name in PAPERS:
            source = ROOT / "examples/academic" / name / "paper.md"
            command = [masu, "build", str(source), "-o", f"{work}/{name}.pdf", "--no-manifest"]
            report.time(name, command, max(args.runs, 5), MASU_TRACE="1")

        check = cargo + ["check", "--workspace", "--all-targets", "--locked"]
        clippy = cargo + ["clippy", "--workspace", "--all-targets", "--locked"]
        compile_tests = cargo + ["test", "--workspace", "--locked", "--no-run"]
        for name, command in (("cargo check", check), ("cargo clippy", clippy)):
            once(command, {})
            report.time(f"{name} after an edit", command, args.runs, before=touch)
        once(compile_tests, {})
        report.time("incremental test build", compile_tests, args.runs, before=touch)
        report.time("cargo test, running only", cargo + ["test", "--workspace", "--locked"], args.runs)
        report.time("test-fast", cargo + ["test", "--workspace", "--lib", "--bins", "--locked"], args.runs)
        report.time("test-layout", layout, args.runs)
        report.time("test-repro", repro + [f"{work}/repro"], args.runs)

        if args.full:
            own = {"CARGO_TARGET_DIR": f"{work}/target"}

            def clean():
                shutil.rmtree(own["CARGO_TARGET_DIR"], ignore_errors=True)

            report.time("clean test build", compile_tests, 1, before=clean, **own)
            release = cargo + ["build", "--release", "--locked", "-p", "masu-cli"]
            report.time("clean release build", release, 1, before=clean, **own)
            report.time("release build after an edit", release, 1, before=touch, **own)
            clean()
            report.time("test-all (check.sh)", ["sh", "scripts/check.sh"], 1)
            for count in args.jobs.split(","):
                report.time(f"test-repro, {count} jobs", repro + [f"{work}/repro"], args.runs, MASU_JOBS=count)
                report.time(f"test-layout, {count} jobs", layout, 1, MASU_JOBS=count)
    if args.json:
        args.json.write_text(json.dumps({"machine": machine, "entries": report.entries}, indent=2) + "\n")


if __name__ == "__main__":
    main()
