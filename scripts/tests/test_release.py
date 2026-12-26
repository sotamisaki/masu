"""What a release accepts, and what it does when a registry, a publish or a
file is not as expected. npm, PyPI and GitHub are stood in for: nothing here
reaches the network, and passing says nothing about their authentication."""
import base64
import contextlib
import hashlib
import importlib.util
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPTS = Path(__file__).resolve().parent.parent
ROOT = SCRIPTS.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(SCRIPTS))
import package  # noqa: E402
import release  # noqa: E402
import version  # noqa: E402

V = version.current()
TAG, COMMIT, REPOSITORY = f"v{V}", "a" * 40, "sotamisaki/masu"


def binary(target):
    """Bytes with the header of an executable for `target`, and nothing else."""
    _, os_name, cpu = package.TARGETS[target]
    head = bytearray(128)
    if os_name == "linux":
        head[:4] = b"\x7fELF"
        head[18:20] = {"x64": 0x3E, "arm64": 0xB7}[cpu].to_bytes(2, "little")
    elif os_name == "darwin":
        head[:4] = b"\xcf\xfa\xed\xfe"
        head[4:8] = {"x64": 0x01000007, "arm64": 0x0100000C}[cpu].to_bytes(4, "little")
    else:
        head[:2], head[60:64], head[64:68] = b"MZ", (64).to_bytes(4, "little"), b"PE\0\0"
        head[68:70] = {"x64": 0x8664, "arm64": 0xAA64}[cpu].to_bytes(2, "little")
    return bytes(head) + target.encode()


def script(name, *arguments):
    return subprocess.run([sys.executable, str(SCRIPTS / f"{name}.py"), *map(str, arguments)],
                          capture_output=True, text=True, env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"})


def setUpModule():
    """One complete release of fake executables, shared by the tests."""
    global WORK, BIN, DIST
    WORK = Path(tempfile.mkdtemp())
    BIN, DIST = WORK / "bin", WORK / "dist"
    BIN.mkdir()
    DIST.mkdir()
    for target in package.RELEASE:
        package.executable_path(BIN, target).write_bytes(binary(target))
    (DIST / "THIRD_PARTY_LICENSES").write_text("notices\n", encoding="utf-8")
    for name in ("package", "bundle"):
        done = script(name, "--bin-dir", BIN, "--out", DIST, "--require-all")
        if done.returncode:
            raise AssertionError(done.stderr)


def tearDownModule():
    shutil.rmtree(WORK)


class Done:
    def __init__(self, returncode=0, stdout="", stderr=""):
        self.returncode, self.stdout, self.stderr = returncode, stdout, stderr


class World:
    """npm, PyPI, the GitHub releases and the commands that change them."""

    def __init__(self):
        self.npm = {}  # name -> {version: (tarball, commit)}
        self.pypi = {}  # filename -> sha256
        self.releases = []
        self.calls = []
        self.fail = {}  # package name -> "refused" or "answer lost"
        self.on_main, self.ci = True, "success"

    def fetch(self, url, accept="application/json"):
        if match := re.fullmatch(r"https://registry.npmjs.org/-/npm/v1/attestations/(.+)@(.+)", url):
            data, commit = self.npm[match[1]][match[2]]
            statement = {
                "subject": [{"digest": {"sha512": hashlib.sha512(data).hexdigest()}}],
                "predicate": {"buildDefinition": {
                    "externalParameters": {"workflow": {
                        "repository": f"https://github.com/{REPOSITORY}", "path": release.WORKFLOW,
                        "ref": f"refs/tags/{TAG}"}},
                    "resolvedDependencies": [{"digest": {"gitCommit": commit}}]}},
            }
            payload = base64.b64encode(json.dumps(statement).encode()).decode()
            return {"attestations": [{"predicateType": "https://slsa.dev/provenance/v1",
                                      "bundle": {"dsseEnvelope": {"payload": payload}}}]}
        if match := re.fullmatch(r"https://registry.npmjs.org/([^/]+)(?:/(.+))?", url):
            versions = self.npm.get(match[1])
            if versions is None or (match[2] and match[2] not in versions):
                return None
            if match[2]:
                return {"dist": {"integrity": release.integrity(versions[match[2]][0])}}
            return {"versions": dict.fromkeys(versions), "dist-tags": {"latest": max(versions)}}
        if url.endswith("/json"):
            urls = [{"filename": n, "digests": {"sha256": d}} for n, d in self.pypi.items()]
            return {"urls": urls} if urls else None
        if url.endswith("/provenance"):
            return {"attestation_bundles": [{"publisher": {
                "kind": "GitHub", "repository": REPOSITORY, "workflow": "release.yml"}}]}
        raise AssertionError(url)

    def run(self, *command):
        self.calls.append(command)
        if command[:2] == ("npm", "--version"):
            return Done(stdout="11.21.3\n")
        if command[0] == "npm":
            path = Path(command[2] if command[1] == "publish" else command[3])
            name = path.name.removesuffix(f"-{V}.tgz")
            if "--dry-run" in command:
                return Done()
            how = self.fail.pop(name, None)
            if how != "refused":
                self.npm.setdefault(name, {})[V] = (path.read_bytes(), COMMIT)
            return Done(1, stderr="E500") if how else Done()
        if command[:2] == ("git", "merge-base"):
            return Done(0 if self.on_main else 1)
        if command[:2] == ("git", "ls-remote"):
            return Done(stdout=f"{COMMIT}\trefs/tags/{TAG}\n")
        if command[:2] == ("gh", "api") and "workflows/ci.yml" in command[2]:
            return Done(stdout=json.dumps({"workflow_runs": [{"conclusion": self.ci, "status": "completed"}]}))
        if command[:2] == ("gh", "api") and "--slurp" in command:
            return Done(stdout=json.dumps([self.releases]))
        if command[:4] == ("gh", "api", "-X", "PATCH"):
            self.releases[0]["draft"] = False
            return Done()
        if command[:3] == ("gh", "release", "create"):
            self.releases.append({"id": 1, "tag_name": TAG, "draft": True, "assets": [],
                                  "prerelease": "--prerelease" in command})
            return Done()
        if command[:3] == ("gh", "release", "upload"):
            for path in map(Path, command[4:command.index("--repo")]):
                self.releases[0]["assets"].append(
                    {"name": path.name, "state": "uploaded",
                     "digest": "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()})
            return Done()
        raise AssertionError(command)

    def published(self):
        """The packages npm was asked to publish, in order."""
        return [Path(c[-6]).name.removesuffix(f"-{V}.tgz")
                for c in self.calls if c[0] == "npm" and "--provenance" in c]


class Released(unittest.TestCase):
    def setUp(self):
        self.world = World()
        patches = [
            mock.patch.object(release, "fetch", self.world.fetch),
            mock.patch.object(release, "run", self.world.run),
            mock.patch.object(release, "sleep", lambda seconds: None),
            mock.patch.dict(os.environ, {"TAG": TAG, "GITHUB_SHA": COMMIT, "GITHUB_REPOSITORY": REPOSITORY}),
        ]
        for patch in patches:
            patch.start()
            self.addCleanup(patch.stop)
        os.environ.pop("GITHUB_OUTPUT", None)
        quiet = contextlib.redirect_stdout(io.StringIO())
        quiet.__enter__()
        self.addCleanup(quiet.__exit__, None, None, None)

    def existing(self):
        """Every package released once before."""
        for name in release.npm_names():
            self.world.npm[name] = {"0.0.1": (b"old", COMMIT)}

    def publish(self, mode="trusted"):
        release.publish_npm(DIST, V, mode, "latest")

    def refused(self, message, call, *arguments):
        with self.assertRaisesRegex(release.Refused, message):
            call(*arguments)


class Npm(Released):
    def test_platform_packages_go_first_and_a_rerun_publishes_nothing(self):
        self.existing()
        self.publish()
        self.assertEqual(self.world.published(), release.npm_names())
        dry = [c for c in self.world.calls if "--dry-run" in c]
        first = next(i for i, c in enumerate(self.world.calls) if "--provenance" in c)
        self.assertEqual(len(dry), 7)
        self.assertLess(self.world.calls.index(dry[-1]), first)
        self.assertNotIn("stage", {c[1] for c in self.world.calls if c[0] == "npm"})
        self.world.calls.clear()
        self.publish()
        self.assertEqual(self.world.published(), [])

    def test_a_failure_keeps_the_main_package_back_and_can_be_resumed(self):
        self.existing()
        names = release.npm_names()
        self.world.fail[names[3]] = "refused"
        self.refused("failed for " + names[3], self.publish)
        self.assertNotIn(V, self.world.npm["masu"])
        self.world.calls.clear()
        self.publish()
        self.assertEqual(self.world.published(), names[3:])

    def test_a_publish_whose_answer_was_lost_counts(self):
        self.existing()
        self.world.fail["masu"] = "answer lost"
        self.publish()
        self.assertIn(V, self.world.npm["masu"])

    def test_other_contents_under_the_version_stop_everything(self):
        self.existing()
        self.world.npm["masu"][V] = (b"someone else's", COMMIT)
        self.refused("other contents", self.publish)
        self.assertEqual(self.world.published(), [])

    def test_the_same_bytes_from_another_commit_are_not_accepted(self):
        self.existing()
        self.world.npm["masu"][V] = ((DIST / "npm" / f"masu-{V}.tgz").read_bytes(), "b" * 40)
        self.refused("without provenance from this tag and commit", self.publish)

    def test_the_first_release_is_staged_and_only_on_request(self):
        self.refused("First release", self.publish)
        self.publish("bootstrap")
        staged = [c for c in self.world.calls if "--provenance" in c]
        self.assertEqual({c[1:3] for c in staged}, {("stage", "publish")})
        self.assertEqual(self.world.published(), release.npm_names())

    def test_bootstrap_is_refused_once_everything_has_been_released(self):
        self.existing()
        self.refused("trusted publishing", self.publish, "bootstrap")
        self.refused("NPM_PUBLISH_MODE", self.publish, "token")


class PyPI(Released):
    def test_only_missing_wheels_are_uploaded(self):
        all_wheels = release.pypi_missing(DIST, V)
        self.assertEqual(len(all_wheels), 6)
        for name in all_wheels[:4]:
            self.world.pypi[name] = release.sha256((DIST / "python" / name).read_bytes())
        self.assertEqual(release.pypi_missing(DIST, V), all_wheels[4:])

    def test_other_contents_or_unknown_files_stop(self):
        name = release.pypi_missing(DIST, V)[0]
        self.world.pypi = {name: "0" * 64}
        self.refused("other contents", release.pypi_missing, DIST, V)
        self.world.pypi = {"masu-0-py3-none-any.whl": "0" * 64}
        self.refused("did not build", release.pypi_missing, DIST, V)


class GitHub(Released):
    def test_draft_then_publish_and_rerun(self):
        release.draft(DIST, V)
        release.draft(DIST, V)
        uploads = [c for c in self.world.calls if c[:3] == ("gh", "release", "upload")]
        self.assertEqual(len(uploads), 1)
        self.assertEqual(len(self.world.releases[0]["assets"]), 23)
        self.assertTrue(self.world.releases[0]["draft"])
        release.publish_release(DIST, V, latest=True)
        release.publish_release(DIST, V, latest=True)
        self.assertEqual(sum("PATCH" in c for c in self.world.calls), 1)

    def test_an_interrupted_upload_is_completed(self):
        release.draft(DIST, V)
        dropped = self.world.releases[0]["assets"].pop()
        release.draft(DIST, V)
        self.assertIn(dropped, self.world.releases[0]["assets"])

    def test_a_published_release_is_never_changed(self):
        release.draft(DIST, V)
        self.world.releases[0]["draft"] = False
        self.world.releases[0]["assets"][0]["digest"] = "sha256:" + "0" * 64
        self.refused("other contents", release.draft, DIST, V)
        self.world.releases[0]["assets"].pop(0)
        self.refused("published release .* lacks", release.draft, DIST, V)

    def test_a_moved_tag_stops(self):
        os.environ["GITHUB_SHA"] = "b" * 40
        self.refused("now points at", release.draft, DIST, V)

    def test_preflight_needs_main_and_passing_ci(self):
        with mock.patch.object(version, "check", lambda tag: V):
            release.preflight()
            self.world.ci = "failure"
            self.refused("CI has not passed", release.preflight)
            self.world.on_main = False
            self.refused("not on main", release.preflight)


class Completeness(Released):
    def copy(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        return Path(shutil.copytree(DIST, Path(directory.name) / "dist"))

    def test_the_built_release_is_complete(self):
        release.verify_dist(DIST, V)

    def test_missing_changed_or_extra_files_are_found(self):
        wheel = next((DIST / "python").iterdir()).name
        dist = self.copy()
        (dist / "python" / wheel).unlink()
        self.refused("missing", release.verify_dist, dist, V)
        dist = self.copy()
        (dist / "python" / wheel).write_bytes(b"changed")
        self.refused("does not match SHA256SUMS", release.verify_dist, dist, V)
        dist = self.copy()
        (dist / "npm/extra.tgz").write_bytes(b"")
        self.refused("unexpected", release.verify_dist, dist, V)

    def test_every_executable_is_required_and_must_be_what_it_says(self):
        for fault, message in ((lambda p: p.unlink(), "is missing"),
                               (lambda p: p.write_bytes(binary("x86_64-apple-darwin")), "found darwin-x64")):
            with tempfile.TemporaryDirectory() as directory:
                bin_dir = Path(shutil.copytree(BIN, Path(directory) / "bin"))
                fault(bin_dir / "masu-aarch64-unknown-linux-musl")
                for name in ("package", "bundle"):
                    done = script(name, "--bin-dir", bin_dir, "--out", self.copy(), "--require-all")
                    self.assertNotEqual(done.returncode, 0)
                    self.assertIn(message, done.stderr)


class Versions(unittest.TestCase):
    def test_every_copy_in_the_repository_agrees(self):
        self.assertEqual(version.check(), V)

    def test_what_each_registry_is_told(self):
        self.assertEqual([version.pep440(v) for v in ("0.1.0", "0.2.0-beta.1", "1.0.0-rc.1", "1.0.0-alpha.0")],
                         ["0.1.0", "0.2.0b1", "1.0.0rc1", "1.0.0a0"])
        self.assertEqual(version.dist_tag("0.1.0", None), "latest")
        self.assertEqual(version.dist_tag("0.2.0-beta.1", "0.1.0"), "beta")
        self.assertEqual(version.dist_tag("1.0.0-rc.1", "0.1.0"), "rc")
        self.assertEqual(version.dist_tag("0.1.1", "0.2.0"), "release-0.1")
        self.assertEqual(version.dist_tag("0.2.0", "0.2.0"), "latest")
        self.assertEqual(version.dist_tag("0.2.0", "0.0.0-stage"), "latest")
        for wrong in ("1.0", "01.0.0", "1.0.0-beta", "1.0.0-dev.1", "1.0.0+build", "v1.0.0"):
            self.assertRaises(SystemExit, version.parse, wrong)

    def test_set_writes_every_copy_and_a_tag_needs_a_dated_entry(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ("Cargo.toml", "Cargo.lock", "CHANGELOG.md", "crates/masu-cli/Cargo.toml",
                         "packages/javascript/package.json", "packages/python/masu/__init__.py"):
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(ROOT / name, root / name)
            log = root / "CHANGELOG.md"
            log.write_text("# Changelog\n\n## Unreleased\n\nNew.\n\n" + log.read_text(encoding="utf-8"),
                           encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                version.set_version("9.0.0-rc.1", root=root)
            self.assertEqual(version.check(root=root), "9.0.0-rc.1")
            locked = (root / "Cargo.lock").read_text(encoding="utf-8")
            self.assertEqual(locked.count('version = "9.0.0-rc.1"'), 2)
            with self.assertRaisesRegex(SystemExit, "no '## 9.0.0-rc.1' entry"):
                version.check("v9.0.0-rc.1", root=root)
            with contextlib.redirect_stdout(io.StringIO()):
                version.set_version("9.0.0-rc.1", date="2027-01-02", root=root)
            self.assertEqual(version.check("v9.0.0-rc.1", root=root), "9.0.0-rc.1")
            with self.assertRaisesRegex(SystemExit, "does not match"):
                version.check("v9.0.0", root=root)
            log.write_text("## 9.0.0-rc.1 (unreleased)\n\nNew.\n", encoding="utf-8")
            with self.assertRaisesRegex(SystemExit, "date the CHANGELOG"):
                version.check("v9.0.0-rc.1", root=root)
            package_json = root / "packages/javascript/package.json"
            package_json.write_text(package_json.read_text(encoding="utf-8").replace(
                '"masu-linux-x64": "9.0.0-rc.1"', '"masu-linux-x64": "0.0.1"'), encoding="utf-8")
            with self.assertRaisesRegex(SystemExit, "optionalDependencies.masu-linux-x64 says 0.0.1"):
                version.check(root=root)


class Workflows(unittest.TestCase):
    """Who can start a release and who may write. Read from the text: the
    standard library has no YAML parser."""

    def setUp(self):
        self.files = {p.name: p.read_text(encoding="utf-8") for p in (ROOT / ".github/workflows").glob("*.yml")}
        head, body = self.files["release.yml"].split("\njobs:\n")
        parts = re.split(r"(?m)^  ([a-z-]+):\n", body)
        self.head, self.jobs = head, dict(zip(parts[1::2], parts[2::2]))

    def test_only_a_version_tag_publishes(self):
        on = re.search(r"(?m)^on:\n((?:  .*\n)+)", self.head)[1]
        self.assertEqual(on, '  push:\n    tags: ["v*"]\n')
        for name, text in self.files.items():
            self.assertNotIn("pull_request_target", text, name)
            if name != "release.yml":
                self.assertNotRegex(text, r"(?m)^\s+(contents|id-token|attestations): write", name)
                self.assertNotRegex(text, r"(npm|gh release|twine) (publish|create|upload)", name)

    def test_actions_are_pinned_to_commits(self):
        for name, text in self.files.items():
            for used in re.findall(r"uses: (\S+)", text):
                self.assertRegex(used, r"^(\./|[\w./-]+@[0-9a-f]{40}$)", name)

    def test_permissions_are_given_only_where_needed(self):
        may = lambda permission: {job for job, text in self.jobs.items() if f"{permission}: write" in text}
        self.assertEqual(may("contents"), {"draft", "github-release"})
        self.assertEqual(may("id-token"), {"attest", "npm", "npm-bootstrap", "pypi"})
        self.assertEqual(may("attestations"), {"attest"})
        self.assertNotIn("write", self.head)

    def test_only_the_bootstrap_job_sees_a_token(self):
        holding = {job for job, text in self.jobs.items() if "secrets." in text}
        self.assertEqual(holding, {"npm-bootstrap"})

    def test_no_value_is_expanded_into_a_shell_command(self):
        for name, text in self.files.items():
            lines = text.splitlines()
            for at, line in enumerate(lines):
                if match := re.match(r"( *(?:- )?)run: (.*)", line):
                    block = [match[2]]
                    # A block scalar ends where the indentation returns to its key.
                    for after in lines[at + 1:]:
                        if not match[2].startswith("|") or (after.strip() and not after.startswith(" " * (len(match[1]) + 1))):
                            break
                        block.append(after)
                    self.assertNotIn("${{", "\n".join(block), f"{name}:{at + 1}")


if __name__ == "__main__":
    unittest.main()
