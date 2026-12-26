"""The scripts themselves: what they do when something fails, how many jobs they
run, and which changes CI may check without release builds."""
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent.parent
ROOT = SCRIPTS.parent


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), SCRIPTS / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


sys.dont_write_bytecode = True
jobs = load("jobs")
scope = load("ci-scope")
SHELLS = [shell for shell in ("sh", "bash") if shutil.which(shell)]
GIB = 2**30


def executable(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(f"#!/bin/sh\n{text}\n", encoding="utf-8", newline="\n")
    path.chmod(0o755)
    return path


@unittest.skipIf(os.name == "nt", "the fake tools are shell scripts")
class Failures(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.work = Path(directory.name)
        # Anything that runs the executable after a failed build leaves this.
        self.ran = self.work / "ran"
        executable(self.work / "bin/cargo", "exit 42")

    def dev(self, shell, *command, **environment):
        path = f"{self.work / 'bin'}{os.pathsep}{os.environ['PATH']}"
        env = {k: v for k, v in os.environ.items() if k != "MASU"}
        env |= {"PATH": path, "CARGO_TARGET_DIR": str(self.work / "target"), "MASU_FONTS_READY": "1"}
        return subprocess.run(
            [shell, str(SCRIPTS / "dev.sh"), *command],
            env=env | environment, capture_output=True, text=True, timeout=120,
        )

    def test_a_failed_build_stops_every_command(self):
        for stale in (True, False):
            if stale:
                executable(self.work / "target/debug/masu", f"touch '{self.ran}'")
            else:
                shutil.rmtree(self.work / "target")
            for shell in SHELLS:
                for command in ("test-layout", "test-repro", "test-wrappers", "bench"):
                    with self.subTest(shell=shell, command=command, stale=stale):
                        run = self.dev(shell, command)
                        self.assertEqual(run.returncode, 42, run.stderr)
                        self.assertFalse(self.ran.exists(), "an older executable was run")

    def test_a_named_executable_that_is_not_one_stops(self):
        plain = self.work / "plain"
        plain.write_text("")
        for shell in SHELLS:
            for name in (self.work / "none", plain, self.work):
                with self.subTest(shell=shell, name=name.name):
                    run = self.dev(shell, "test-repro", MASU=str(name))
                    self.assertEqual(run.returncode, 2, run.stderr)
                    self.assertIn("not an executable", run.stderr)

    def test_a_named_executable_is_checked_without_a_build(self):
        fake = executable(self.work / "my masu", f"touch '{self.ran}'; exit 7")
        for shell in SHELLS:
            with self.subTest(shell=shell):
                self.ran.unlink(missing_ok=True)
                run = self.dev(shell, "test-repro", MASU=str(fake))
                # Cargo would have ended it with 42 before anything ran.
                self.assertNotIn(run.returncode, (0, 42), run.stderr)
                self.assertTrue(self.ran.exists())
                self.assertIn("reproducibility check failed", run.stderr)

    def test_a_font_that_cannot_be_fetched_stops(self):
        shutil.copytree(SCRIPTS, self.work / "tree/scripts")
        (self.work / "tree/assets").mkdir()
        shutil.copy(ROOT / "assets/fonts.sha256", self.work / "tree/assets")
        executable(self.work / "bin/curl", "echo 'curl: (22) 503' >&2; exit 22")
        run = subprocess.run(
            ["sh", str(self.work / "tree/scripts/fetch-fonts.sh")],
            env=os.environ | {"PATH": f"{self.work / 'bin'}{os.pathsep}{os.environ['PATH']}"},
            capture_output=True, text=True, timeout=60,
        )
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("could not fetch https://", run.stderr)
        self.assertFalse(list((self.work / "tree/assets/fonts").glob("*.otf")))


def tree(directory, files):
    root = Path(directory)
    for name, content in files.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text(content)
    return root


class Jobs(unittest.TestCase):
    def count(self, files=None, cpus=32, **environment):
        with tempfile.TemporaryDirectory() as directory:
            files = {"proc/meminfo": f"MemAvailable: {64 * 2**20} kB\n"} | (files or {})
            return jobs.jobs(environment, tree(directory, files), cpus)

    def test_the_asked_number(self):
        for asked, expected in (("1", 1), ("12", 12), ("64", 64), ("65", 64), ("9" * 30, 64), ("", 8)):
            with self.subTest(asked=asked):
                self.assertEqual(self.count(MASU_JOBS=asked), expected)

    def test_what_is_not_a_number_of_jobs(self):
        for asked in ("0", "00", "-1", "+2", "1.5", "two", " 2", "２"):
            with self.subTest(asked=asked), self.assertRaises(ValueError):
                self.count(MASU_JOBS=asked)

    def test_processors(self):
        self.assertEqual(self.count(cpus=3), 3)
        self.assertEqual(self.count(cpus=1), 1)

    def test_limits_of_a_container(self):
        v2 = "sys/fs/cgroup/"
        cases = {
            "v2 quota": ({v2 + "cpu.max": "200000 100000"}, 2),
            "v2 quota under one": ({v2 + "cpu.max": "50000 100000"}, 1),
            "v2 none": ({v2 + "cpu.max": "max 100000", v2 + "memory.max": "max"}, 8),
            "v2 memory": ({v2 + "memory.max": str(2 * GIB), v2 + "memory.current": str(GIB // 2)}, 3),
            "v2 cache is free": ({
                v2 + "memory.max": str(2 * GIB), v2 + "memory.current": str(2 * GIB),
                v2 + "memory.stat": f"anon 1\ninactive_file {GIB}\n",
            }, 2),
            "v2 full": ({v2 + "memory.max": str(GIB), v2 + "memory.current": str(GIB)}, 1),
            "v2 parent": ({
                "proc/self/cgroup": "0::/a/b\n", v2 + "a/b/cpu.max": "max 100000",
                v2 + "a/cpu.max": "300000 100000",
            }, 3),
            "v1 quota": ({v2 + "cpu/cpu.cfs_quota_us": "400000", v2 + "cpu/cpu.cfs_period_us": "100000"}, 4),
            "v1 no quota": ({v2 + "cpu/cpu.cfs_quota_us": "-1", v2 + "cpu/cpu.cfs_period_us": "100000"}, 8),
            "v1 memory": ({
                v2 + "memory/memory.limit_in_bytes": str(GIB), v2 + "memory/memory.usage_in_bytes": "0",
            }, 2),
            "v1 unlimited": ({v2 + "memory/memory.limit_in_bytes": "9223372036854771712"}, 8),
            "host memory": ({"proc/meminfo": "MemAvailable: 1048576 kB\n"}, 2),
        }
        for name, (files, expected) in cases.items():
            with self.subTest(name):
                self.assertEqual(self.count(files), expected)

    def test_the_command(self):
        for asked, status, printed in (("3", 0, "3\n"), ("0", 1, "")):
            run = subprocess.run(
                [sys.executable, str(SCRIPTS / "jobs.py")],
                env=os.environ | {"MASU_JOBS": asked}, capture_output=True, text=True,
            )
            self.assertEqual((run.returncode, run.stdout), (status, printed), run.stderr)


class Scope(unittest.TestCase):
    def test_what_is_distributed_is_packaged(self):
        for path in (
            "README.md", "LICENSE", "licenses/LICENSE-NotoCJK.txt", "assets/fonts.sha256",
            "crates/masu/build.rs", "crates/masu/Cargo.toml", "Cargo.toml", "Cargo.lock",
            "rust-toolchain.toml", ".cargo/config.toml", "scripts/package.py", "scripts/bundle.py",
            "scripts/licenses.py", "scripts/fetch-fonts.sh", "scripts/verify-packages.sh",
            "scripts/ci-scope.py", "packages/python/masu/__init__.py", "packages/javascript/index.js",
            "bundle/setup.sh", "skills/masu/SKILL.md", ".github/workflows/ci.yml", "something-new",
        ):
            with self.subTest(path):
                self.assertTrue(scope.release([path]))
                self.assertTrue(scope.release(["docs/cli.md", path]))

    def test_what_the_tests_cover_is_not(self):
        self.assertFalse(scope.release([
            "crates/masu/src/emit.rs", "crates/masu-cli/src/main.rs", "crates/masu/tests/engine.rs",
            "crates/masu/themes/common.typ", "docs/cli.md", "examples/academic/english-single/paper.pdf",
            "scripts/layout-check.py", "scripts/tests/test_scripts.py", "CHANGELOG.md",
        ]))

    def test_an_unknown_change_is_packaged(self):
        self.assertTrue(scope.release([]))
        self.assertTrue(scope.release([""]))


if __name__ == "__main__":
    unittest.main()
