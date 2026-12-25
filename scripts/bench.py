#!/usr/bin/env python3
"""Time how long documents and checks take on this machine.

usage: bench.py <masu> [runs]
Prints the median of each in seconds. Timings depend on the machine and on what
else it is doing: compare only figures taken one after the other.
"""
import os
import platform
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def timed(command, runs):
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        subprocess.run(command, cwd=ROOT, check=True, capture_output=True)
        times.append(time.perf_counter() - start)
    return statistics.median(times)


def main():
    masu = str(Path(sys.argv[1]).resolve())
    runs = int(sys.argv[2]) if len(sys.argv) > 2 else 5
    load = f", load {os.getloadavg()[0]:.1f}" if hasattr(os, "getloadavg") else ""
    print(f"{platform.system()} {platform.machine()}, {os.cpu_count()} processors{load}; median of {runs}")
    with tempfile.TemporaryDirectory() as work:
        for name in ("english-single", "english-double", "japanese-single", "japanese-double"):
            source = ROOT / "examples/academic" / name / "paper.md"
            command = [masu, "build", str(source), "-o", f"{work}/{name}.pdf", "--no-manifest"]
            print(f"{timed(command, runs):8.3f}  {name}")
        print(f"{timed(['sh', 'scripts/reproducibility.sh', masu, 'examples', f'{work}/repro'], runs):8.3f}  reproducibility")
    print(f"{timed([sys.executable, 'scripts/layout-check.py', masu], runs):8.3f}  layout checks")


if __name__ == "__main__":
    main()
