#!/usr/bin/env python3
"""How many builds to run at once, for every script that runs several.

usage: jobs.py

MASU_JOBS, a whole number from 1, decides when it is set; more than 64 is
taken as 64. Otherwise one per processor this process may use, no more than 8
and no more than the memory left allows. Processor affinity and the limits of
a container (cgroup v1 and v2) count, not only what the host has.
"""
import ctypes
import os
import subprocess
import sys
from pathlib import Path

LIMIT = 8
MOST = 64
# A build takes under 300 MB; the rest is room for what runs it.
PER_JOB = 512 * 2**20
# A limit this large is how cgroup v1 writes "none".
UNLIMITED = 2**60


def read(path):
    try:
        return path.read_text().strip()
    except OSError:
        return ""


def number(path):
    text = read(path)
    return int(text) if text.isdigit() and int(text) < UNLIMITED else None


def groups(root, controller):
    """The directories whose limits apply: the cgroup of this process and every
    one above it. `controller` is "" for cgroup v2."""
    base = root / "sys/fs/cgroup" / controller
    for line in read(root / "proc/self/cgroup").splitlines():
        _, names, path = line.split(":", 2)
        if controller in names.split(","):
            break
    else:
        path = "/"
    here = base / path.lstrip("/")
    # Inside a container the path may be the host's, and not mounted here.
    if not here.is_dir():
        here = base
    while True:
        yield here
        if here == base:
            return
        here = here.parent


def cpu_quota(root):
    """The processors the cgroup allows, or None."""
    found = []
    for directory in groups(root, ""):
        fields = read(directory / "cpu.max").split()
        if len(fields) == 2 and fields[0].isdigit() and int(fields[1]) > 0:
            found.append(int(fields[0]) / int(fields[1]))
    for name in ("cpu", "cpu,cpuacct"):
        for directory in groups(root, name):
            quota, period = number(directory / "cpu.cfs_quota_us"), number(directory / "cpu.cfs_period_us")
            if quota and period:
                found.append(quota / period)
    return max(1, int(min(found))) if found else None


def cgroup_room(root):
    """The memory the cgroup has left, or None."""
    found = []
    for controller, limit_file, used_file, cache in (
        ("", "memory.max", "memory.current", "inactive_file"),
        ("memory", "memory.limit_in_bytes", "memory.usage_in_bytes", "total_inactive_file"),
    ):
        for directory in groups(root, controller):
            limit = number(directory / limit_file)
            if limit is None:
                continue
            used = number(directory / used_file) or 0
            # Cached files are given back when the memory is wanted.
            for line in read(directory / "memory.stat").splitlines():
                name, _, value = line.partition(" ")
                if name == cache:
                    used -= min(used, int(value))
            found.append(max(0, limit - used))
    return min(found) if found else None


def host_room(root):
    """The memory the system can give without swapping, or None."""
    for line in read(root / "proc/meminfo").splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) * 1024
    if sys.platform == "darwin":
        try:
            text = subprocess.run(["vm_stat"], capture_output=True, text=True, check=True).stdout
            page = int(text.split("page size of ")[1].split()[0])
            pages = dict(line.rstrip(".").split(":", 1) for line in text.splitlines()[1:] if ":" in line)
            free = ("Pages free", "Pages inactive", "Pages speculative", "Pages purgeable")
            return page * sum(int(pages.get(name, "0")) for name in free)
        except (OSError, subprocess.SubprocessError, ValueError, IndexError):
            return None
    if sys.platform == "win32":
        class Status(ctypes.Structure):
            _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
                (name, ctypes.c_ulonglong)
                for name in ("total", "available", "page", "page_free", "virtual", "virtual_free", "extended")
            ]

        status = Status(length=ctypes.sizeof(Status))
        if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
            return status.available
    return None


def processors():
    if hasattr(os, "sched_getaffinity"):
        return len(os.sched_getaffinity(0))
    return os.cpu_count() or 2


def jobs(environment=None, root=Path("/"), cpus=None):
    """The number of jobs. Raises ValueError for a MASU_JOBS that is not one."""
    asked = (os.environ if environment is None else environment).get("MASU_JOBS", "")
    if asked:
        if not (asked.isascii() and asked.isdigit()) or int(asked) < 1:
            raise ValueError(f"MASU_JOBS must be a whole number from 1, not {asked!r}")
        return min(int(asked), MOST)
    count = min(cpus or processors(), LIMIT)
    quota = cpu_quota(root)
    if quota:
        count = min(count, quota)
    rooms = [room for room in (host_room(root), cgroup_room(root)) if room is not None]
    if rooms:
        count = min(count, max(1, min(rooms) // PER_JOB))
    return max(1, count)


if __name__ == "__main__":
    try:
        print(jobs())
    except ValueError as error:
        sys.exit(str(error))
