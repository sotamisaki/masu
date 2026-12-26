#!/usr/bin/env python3
"""The steps of a release that .github/workflows/release.yml runs.

usage: release.py preflight           the tag may be released at all
       release.py verify-dist         dist/ holds exactly one complete release
       release.py gate                no registry holds something else under this version
       release.py draft               a draft GitHub Release with every file
       release.py npm --mode M        publish to npm: trusted, or bootstrap (staged)
       release.py pypi-pending DIR    copy into DIR the wheels PyPI does not have yet
       release.py publish-release     take the GitHub Release out of draft
       release.py verify-published    what the three places serve is what was built

Publishing to three places cannot be atomic, so every step can be run again.
What is already published is compared with what was built, by hash and by
provenance: the same is left alone, anything else stops the release. Nothing is
ever deleted from or replaced on a registry, or on a published release.

The tag, commit and repository come from TAG, GITHUB_SHA and GITHUB_REPOSITORY.
"""
import argparse
import base64
import email
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import package  # noqa: E402
import version  # noqa: E402

ROOT = version.ROOT
WORKFLOW = ".github/workflows/release.yml"
NPM = "https://registry.npmjs.org"
PYPI = "https://pypi.org"
# `npm stage publish` appeared in 11.15.0; trusted publishing in 11.5.1.
NPM_MINIMUM = (11, 15, 0)


class Refused(SystemExit):
    def __init__(self, message: str):
        super().__init__(f"release: {message}")


# --- the outside world, replaced in the tests ---------------------------------

def fetch(url: str, accept: str = "application/json") -> dict | None:
    """The JSON at `url`, or None when there is nothing there."""
    request = urllib.request.Request(url, headers={"Accept": accept, "User-Agent": "masu-release",
                                                   "Cache-Control": "no-cache"})
    for attempt in range(6):
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                return json.load(response)
        except urllib.error.HTTPError as error:
            if error.code == 404:
                return None
            failure = f"HTTP {error.code}"
            if error.code < 500 and error.code != 429:
                break
        except (urllib.error.URLError, TimeoutError, ConnectionError, json.JSONDecodeError) as error:
            failure = str(error)
        sleep(2 ** attempt)
    # An unreadable registry must not look like an empty one.
    raise Refused(f"cannot read {url}: {failure}")


def run(*command: str) -> subprocess.CompletedProcess:
    program = shutil.which(command[0]) or command[0]
    return subprocess.run([program, *command[1:]], capture_output=True, text=True, encoding="utf-8")


def sleep(seconds: float) -> None:
    time.sleep(seconds)


def must(*command: str) -> str:
    result = run(*command)
    if result.returncode:
        raise Refused(f"`{' '.join(command)}` failed:\n{result.stdout}{result.stderr}")
    return result.stdout


# --- what was built -----------------------------------------------------------

def environment(name: str) -> str:
    value = os.environ.get(name, "")
    if not value:
        raise Refused(f"{name} is not set")
    return value


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def integrity(data: bytes) -> str:
    return "sha512-" + base64.b64encode(hashlib.sha512(data).digest()).decode()


def platforms() -> dict[str, tuple[str, str, str]]:
    """target -> (wheel tag, npm os, npm cpu) of the released targets."""
    return {target: package.TARGETS[target] for target in package.RELEASE}


def npm_names() -> list[str]:
    """In the order they are published: the package that needs the rest is last."""
    return [f"masu-{os_name}-{cpu}" for _, os_name, cpu in platforms().values()] + ["masu"]


def archive_name(v: str, target: str) -> str:
    return f"masu-{v}-{target}{'.zip' if 'windows' in target else '.tar.gz'}"


def wheel_name(v: str, tag: str) -> str:
    return f"masu-{version.pep440(v)}-py3-none-{tag}.whl"


def expected(v: str) -> list[str]:
    """Every distributable file, relative to dist/."""
    names = [f"release/{archive_name(v, target)}" for target in platforms()]
    names += [f"python/{wheel_name(v, tag)}" for tag, _, _ in platforms().values()]
    names += [f"npm/{name}-{v}.tgz" for name in npm_names()]
    return names + [f"masu-{v}-ai-bundle-linux.zip"]


def read_sums(dist: Path) -> dict[str, str]:
    lines = (dist / "SHA256SUMS").read_text(encoding="utf-8").splitlines()
    return {name: digest for digest, name in (line.split("  ", 1) for line in lines)}


def check_files(dist: Path, names: list[str]) -> None:
    """Fail unless each of `names` is listed in SHA256SUMS and still matches."""
    sums = read_sums(dist)
    for name in names:
        path = dist / name
        if not path.is_file():
            raise Refused(f"{name} is missing")
        if sums.get(name) != sha256(path.read_bytes()):
            raise Refused(f"{name} does not match SHA256SUMS")


def members(path: Path) -> dict[str, bytes]:
    data = path.read_bytes()
    if path.suffix in (".zip", ".whl"):
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            return {name: z.read(name) for name in z.namelist()}
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        return {m.name: tar.extractfile(m).read() for m in tar.getmembers() if m.isfile()}


def verify_dist(dist: Path, v: str) -> None:
    """dist/ is one whole release of `v`: nothing missing, extra or mixed up."""
    wanted = expected(v)
    present = {p.relative_to(dist).as_posix() for sub in ("release", "python", "npm")
               for p in (dist / sub).glob("*")} | {p.name for p in dist.glob("*.zip")}
    listed = set(read_sums(dist))
    for what, found in (("files", present), ("SHA256SUMS", listed)):
        missing, extra = sorted(set(wanted) - found), sorted(found - set(wanted))
        if missing or extra:
            raise Refused(f"{what} of {v}: missing {missing}, unexpected {extra}")
    check_files(dist, wanted)

    def need(condition: bool, message: str) -> None:
        if not condition:
            raise Refused(message)

    binaries = {}
    for target, (tag, os_name, cpu) in platforms().items():
        exe = "masu.exe" if "windows" in target else "masu"
        prefix = f"masu-{v}-{target}"
        archive = members(dist / "release" / archive_name(v, target))
        for name in (exe, "LICENSE", "README.md", "THIRD_PARTY_LICENSES"):
            need(f"{prefix}/{name}" in archive, f"{prefix} has no {name}")
        binary = binaries[target] = archive[f"{prefix}/{exe}"]
        need(package.built_for(binary) == f"{os_name}-{cpu}", f"{prefix} holds another platform's executable")

        wheel = members(dist / "python" / wheel_name(v, tag))
        info = f"masu-{version.pep440(v)}.dist-info"
        need(wheel.get(f"masu/bin/{exe}") == binary, f"the {tag} wheel holds another executable than {prefix}")
        metadata = email.message_from_bytes(wheel[f"{info}/METADATA"])
        need((metadata["Name"], metadata["Version"]) == ("masu", version.pep440(v)),
             f"the {tag} wheel is {metadata['Name']} {metadata['Version']}")
        need(f"{info}/licenses/LICENSE" in wheel, f"the {tag} wheel has no licence")
        record = dict((line.rsplit(",", 2)[0], line.rsplit(",", 2)[1])
                      for line in wheel[f"{info}/RECORD"].decode().splitlines())
        for name, data in wheel.items():
            digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
            if name != f"{info}/RECORD":
                need(record.get(name) == f"sha256={digest}", f"RECORD of the {tag} wheel is wrong about {name}")

        npm = members(dist / "npm" / f"masu-{os_name}-{cpu}-{v}.tgz")
        need(npm.get(f"package/bin/{exe}") == binary, f"masu-{os_name}-{cpu} holds another executable than {prefix}")

    repository = f"git+https://github.com/{os.environ.get('GITHUB_REPOSITORY', 'sotamisaki/masu')}.git"
    for name in npm_names():
        manifest = json.loads(members(dist / "npm" / f"{name}-{v}.tgz")["package/package.json"])
        need((manifest["name"], manifest["version"]) == (name, v), f"{name}-{v}.tgz says it is something else")
        need(manifest.get("repository", {}).get("url") == repository,
             f"{name}: repository.url must be {repository} for provenance")
        need(not manifest.get("private"), f"{name} is private")
        if name == "masu":
            need(manifest.get("optionalDependencies") == {n: v for n in npm_names()[:-1]},
                 "masu does not depend on exactly the six platform packages of this version")
        else:
            need(f"masu-{manifest['os'][0]}-{manifest['cpu'][0]}" == name, f"{name} names another platform")

    bundle = members(dist / f"masu-{v}-ai-bundle-linux.zip")
    for arch in ("x86_64", "aarch64"):
        need(bundle.get(f"masu-{v}/bin/masu-linux-{arch}") == binaries[f"{arch}-unknown-linux-musl"],
             f"the AI bundle lacks the released Linux {arch} executable")
    inner = bundle[f"masu-{v}/SHA256SUMS"].decode().splitlines()
    need(sorted(inner) == sorted(f"{sha256(data)}  {name.removeprefix(f'masu-{v}/')}"
                                 for name, data in bundle.items() if name != f"masu-{v}/SHA256SUMS"),
         "SHA256SUMS inside the AI bundle does not describe it")


def assets(dist: Path, v: str, directory: Path) -> list[Path]:
    """The files of the GitHub Release, side by side, with their checksums."""
    sources = [dist / name for name in expected(v)] + [ROOT / "LICENSE", dist / "THIRD_PARTY_LICENSES"]
    out = []
    for source in sources:
        out.append(Path(shutil.copy(source, directory / source.name)))
    sums = directory / "SHA256SUMS"
    sums.write_bytes("".join(f"{sha256(p.read_bytes())}  {p.name}\n" for p in sorted(out)).encode())
    return out + [sums]


# --- npm ----------------------------------------------------------------------

def check_npm_provenance(name: str, v: str, data: bytes) -> None:
    repository = environment("GITHUB_REPOSITORY")
    document = fetch(f"{NPM}/-/npm/v1/attestations/{name}@{v}")
    wanted = (f"https://github.com/{repository}", WORKFLOW, f"refs/tags/{environment('TAG')}",
              environment("GITHUB_SHA"), hashlib.sha512(data).hexdigest())
    seen = []
    for item in (document or {}).get("attestations", []):
        if not item.get("predicateType", "").startswith("https://slsa.dev/provenance/"):
            continue
        statement = json.loads(base64.b64decode(item["bundle"]["dsseEnvelope"]["payload"]))
        definition = statement["predicate"]["buildDefinition"]
        workflow = definition["externalParameters"]["workflow"]
        found = (workflow["repository"], workflow["path"], workflow["ref"],
                 definition["resolvedDependencies"][0]["digest"]["gitCommit"],
                 statement["subject"][0]["digest"]["sha512"])
        if found == wanted:
            return
        seen.append(found[:4])
    raise Refused(f"{name}@{v} is on npm without provenance from this tag and commit (found {seen or 'none'})")


def npm_state(name: str, v: str, tarball: Path) -> str:
    """'absent', or 'same' when npm already serves exactly this tarball."""
    published = fetch(f"{NPM}/{name}/{v}")
    if published is None:
        return "absent"
    data = tarball.read_bytes()
    served = published.get("dist", {}).get("integrity")
    if served != integrity(data):
        raise Refused(f"{name}@{v} is already on npm with other contents ({served}). "
                      "A version cannot be replaced: release a new one.")
    check_npm_provenance(name, v, data)
    return "same"


def npm_releases(name: str) -> tuple[bool, list[str], str | None]:
    """(the package exists, its real versions, what `latest` points at)."""
    document = fetch(f"{NPM}/{name}")
    if document is None:
        return False, [], None
    real = [v for v in document.get("versions", {}) if version.VERSION.fullmatch(v)]
    return True, real, document.get("dist-tags", {}).get("latest")


def check_npm_mode(mode: str, v: str) -> None:
    releases = {name: npm_releases(name) for name in npm_names()}
    if mode == "trusted":
        missing = [name for name, (exists, _, _) in releases.items() if not exists]
        if missing:
            raise Refused(f"not on npm yet: {', '.join(missing)}. Trusted publishing cannot create a "
                          "package: see 'First release' in docs/release.md")
    elif mode == "bootstrap":
        if all(set(real) - {v} for _, real, _ in releases.values()):
            raise Refused("every package has been released before; remove NPM_PUBLISH_MODE "
                          "and publish with trusted publishing")
    else:
        raise Refused(f"NPM_PUBLISH_MODE is {mode!r}; it is 'trusted', 'bootstrap' or unset")


def wait_for_npm(names: list[str], v: str, dist: Path, minutes: float) -> None:
    waiting, deadline = list(names), minutes * 60
    waited = 0
    while True:
        still = []
        for name in waiting:
            try:
                if npm_state(name, v, dist / "npm" / f"{name}-{v}.tgz") == "absent":
                    still.append(name)
            except Refused as problem:
                # The version can appear before its attestations do.
                if "without provenance" not in str(problem) or waited >= deadline:
                    raise
                still.append(name)
        waiting = still
        if not waiting:
            return
        if waited >= deadline:
            raise Refused(f"after {minutes:g} minutes npm still does not serve {', '.join(waiting)}@{v}. "
                          "Approve what is staged, or wait, then re-run the failed jobs.")
        sleep(20)
        waited += 20


def publish_npm(dist: Path, v: str, mode: str, tag: str) -> None:
    found = tuple(int(n) for n in re.findall(r"\d+", must("npm", "--version"))[:3])
    if found < NPM_MINIMUM:
        raise Refused(f"npm {'.'.join(map(str, found))} is too old; {'.'.join(map(str, NPM_MINIMUM))} or newer")
    check_npm_mode(mode, v)
    names = npm_names()
    tarballs = {name: dist / "npm" / f"{name}-{v}.tgz" for name in names}
    check_files(dist, [f"npm/{t.name}" for t in tarballs.values()])
    # Every conflict is found before anything is published.
    missing = [name for name in names if npm_state(name, v, tarballs[name]) == "absent"]
    options = ["--access", "public", "--tag", tag]
    for name in missing:
        must("npm", "publish", str(tarballs[name].resolve()), "--dry-run", *options)
    command = ["npm", "publish"] if mode == "trusted" else ["npm", "stage", "publish"]

    for group in (names[:-1], names[-1:]):
        for name in group:
            if name not in missing:
                print(f"{name}@{v} is already published and identical")
                continue
            result = run(*command, str(tarballs[name].resolve()), "--provenance", *options)
            print(result.stdout, result.stderr, sep="")
            # A publish whose answer was lost may still have happened.
            if result.returncode and npm_state(name, v, tarballs[name]) == "absent":
                raise Refused(f"`{' '.join(command)}` failed for {name}@{v}. Nothing was retried with "
                              "other credentials. If the version is already staged, approve it on "
                              "npmjs.com, then re-run the failed jobs.")
        if mode == "bootstrap" and set(group) & set(missing):
            print(f"::notice::Approve on npmjs.com (Staged Packages): {', '.join(group)} {v}")
        # `masu` goes out only once all six platform packages are being served.
        wait_for_npm(group, v, dist, minutes=10 if mode == "trusted" else 90)
    print(f"npm serves all {len(names)} packages of {v}")


# --- PyPI ---------------------------------------------------------------------

def pypi_files(v: str) -> dict[str, str]:
    document = fetch(f"{PYPI}/pypi/masu/{version.pep440(v)}/json")
    return {f["filename"]: f["digests"]["sha256"] for f in (document or {}).get("urls", [])}


def check_pypi_provenance(v: str, filename: str) -> None:
    repository = environment("GITHUB_REPOSITORY")
    document = fetch(f"{PYPI}/integrity/masu/{version.pep440(v)}/{filename}/provenance",
                     "application/vnd.pypi.integrity.v1+json")
    publishers = [b.get("publisher", {}) for b in (document or {}).get("attestation_bundles", [])]
    if not any(p.get("kind") == "GitHub" and p.get("repository") == repository
               and p.get("workflow") == WORKFLOW.rsplit("/", 1)[1] for p in publishers):
        raise Refused(f"{filename} is on PyPI without an attestation from {repository} {WORKFLOW}")


def pypi_missing(dist: Path, v: str) -> list[str]:
    """The wheels PyPI does not have, after comparing those it does."""
    names = [wheel_name(v, tag) for tag, _, _ in platforms().values()]
    check_files(dist, [f"python/{name}" for name in names])
    served = pypi_files(v)
    for filename, digest in served.items():
        if filename not in names:
            raise Refused(f"PyPI has {filename} under {v}, which this release did not build")
        if digest != sha256((dist / "python" / filename).read_bytes()):
            raise Refused(f"{filename} is already on PyPI with other contents. "
                          "A file cannot be replaced: release a new version.")
        check_pypi_provenance(v, filename)
    return [name for name in names if name not in served]


# --- GitHub -------------------------------------------------------------------

def releases_of(tag: str) -> list[dict]:
    pages = json.loads(must("gh", "api", "--paginate", "--slurp",
                            f"repos/{environment('GITHUB_REPOSITORY')}/releases?per_page=100"))
    return [release for page in pages for release in page if release["tag_name"] == tag]


def github_release(tag: str) -> dict | None:
    found = releases_of(tag)
    if len(found) > 1:
        raise Refused(f"{len(found)} releases use {tag}; delete the extra drafts")
    return found[0] if found else None


def compare_assets(release: dict, files: list[Path]) -> list[Path]:
    """The files the release lacks; anything that differs stops."""
    served = {a["name"]: a for a in release.get("assets", [])}
    local = {f.name: f for f in files}
    extra = sorted(set(served) - set(local))
    if extra:
        raise Refused(f"the release of {release['tag_name']} has files this run did not build: {extra}")
    missing = []
    for name, path in local.items():
        asset = served.get(name)
        if asset is None:
            missing.append(path)
        elif asset.get("state") != "uploaded" and release["draft"]:
            # What an interrupted upload leaves behind.
            must("gh", "api", "-X", "DELETE",
                 f"repos/{environment('GITHUB_REPOSITORY')}/releases/assets/{asset['id']}")
            missing.append(path)
        elif asset.get("digest") != f"sha256:{sha256(path.read_bytes())}":
            raise Refused(f"{name} in the release of {release['tag_name']} has other contents "
                          f"({asset.get('digest')})")
    if missing and not release["draft"]:
        raise Refused(f"the published release of {release['tag_name']} lacks {[p.name for p in missing]}")
    return missing


def check_tag(tag: str) -> None:
    """The tag still names the commit these files were built from."""
    listed = dict(reversed(line.split("\t")) for line in
                  must("git", "ls-remote", "--tags", "origin", f"refs/tags/{tag}", f"refs/tags/{tag}^{{}}").splitlines())
    commit = listed.get(f"refs/tags/{tag}^{{}}", listed.get(f"refs/tags/{tag}"))
    if commit != environment("GITHUB_SHA"):
        raise Refused(f"tag {tag} now points at {commit}, not at the commit being released")


def notes(v: str, tag: str) -> str:
    repository = environment("GITHUB_REPOSITORY")
    return (f"{version.entry(v)[1]}\n\n## Verifying a download\n\n"
            "```sh\n"
            "sha256sum --check --ignore-missing SHA256SUMS\n"
            f"gh attestation verify <file> --repo {repository} \\\n"
            f"  --signer-workflow {repository}/{WORKFLOW} --source-ref refs/tags/{tag}\n"
            "```\n")


def draft(dist: Path, v: str) -> None:
    tag = environment("TAG")
    repository = environment("GITHUB_REPOSITORY")
    check_tag(tag)
    with tempfile.TemporaryDirectory() as directory:
        files = assets(dist, v, Path(directory))
        release = github_release(tag)
        if release is None:
            body = Path(directory) / "notes.md"
            body.write_text(notes(v, tag), encoding="utf-8")
            prerelease = ["--prerelease"] if version.parse(v)[3] else []
            must("gh", "release", "create", tag, "--repo", repository, "--draft", "--verify-tag",
                 "--title", f"Masu {v}", "--notes-file", str(body), *prerelease)
            release = {"tag_name": tag, "draft": True, "assets": []}
        missing = compare_assets(release, files)
        if missing:
            must("gh", "release", "upload", tag, *map(str, missing), "--repo", repository)
        print(f"{'draft' if release['draft'] else 'published release'} of {tag}: "
              f"{len(files)} files, {len(missing)} uploaded")


def publish_release(dist: Path, v: str, latest: bool) -> None:
    tag = environment("TAG")
    check_tag(tag)
    with tempfile.TemporaryDirectory() as directory:
        files = assets(dist, v, Path(directory))
        release = github_release(tag)
        if release is None:
            raise Refused(f"there is no draft release of {tag}")
        if compare_assets(release, files):
            raise Refused(f"the draft of {tag} is incomplete; re-run the draft job")
        if not release["draft"]:
            print(f"{tag} is already published and identical")
            return
        prerelease = version.parse(v)[3] is not None
        must("gh", "api", "-X", "PATCH",
             f"repos/{environment('GITHUB_REPOSITORY')}/releases/{release['id']}",
             "-F", "draft=false", "-F", f"prerelease={str(prerelease).lower()}",
             "-f", f"make_latest={str(latest and not prerelease).lower()}")
        print(f"published the release of {tag}")


# --- the steps before and after -----------------------------------------------

def output(**values: str) -> None:
    for name, value in values.items():
        print(f"{name}={value}")
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
            f.writelines(f"{name}={value}\n" for name, value in values.items())


def preflight() -> None:
    tag, commit = environment("TAG"), environment("GITHUB_SHA")
    v = version.check(tag)
    if run("git", "merge-base", "--is-ancestor", commit, "origin/main").returncode:
        raise Refused(f"{commit} is not on main; releases are made from main")
    runs = json.loads(must("gh", "api", f"repos/{environment('GITHUB_REPOSITORY')}/actions/workflows/ci.yml/runs"
                                        f"?head_sha={commit}&branch=main&event=push"))["workflow_runs"]
    if not any(r["conclusion"] == "success" for r in runs):
        states = [r["conclusion"] or r["status"] for r in runs] or ["no run"]
        raise Refused(f"CI has not passed on main for {commit} ({', '.join(states)}). "
                      "Wait for it, then re-run this job.")
    output(version=v)


def gate(dist: Path, v: str, mode: str) -> None:
    tag = environment("TAG")
    check_tag(tag)
    check_npm_mode(mode, v)
    for name in npm_names():
        print(f"npm {name}@{v}: {npm_state(name, v, dist / 'npm' / f'{name}-{v}.tgz')}")
    print(f"PyPI lacks {len(pypi_missing(dist, v))} of 6 wheels")
    with tempfile.TemporaryDirectory() as directory:
        release = github_release(tag)
        if release and not release["draft"]:
            compare_assets(release, assets(dist, v, Path(directory)))
    latest = npm_releases("masu")[2]
    npm_tag = version.dist_tag(v, latest)
    output(npm_tag=npm_tag, latest=str(npm_tag == "latest").lower(),
           sums=sha256((dist / "SHA256SUMS").read_bytes()))
    if npm_tag != "latest" and latest is None:
        print("::warning::npm points `latest` at the first version of a new package, "
              "even a pre-release")


def verify_published(dist: Path, v: str) -> None:
    tag = environment("TAG")
    wait_for_npm(npm_names(), v, dist, minutes=10)
    for attempt in range(30):
        missing = pypi_missing(dist, v)
        if not missing:
            break
        sleep(20)
    else:
        raise Refused(f"PyPI does not serve {missing}")
    release = github_release(tag)
    if release is None or release["draft"]:
        raise Refused(f"the release of {tag} is not published")
    if release["prerelease"] != (version.parse(v)[3] is not None):
        raise Refused(f"the release of {tag} is marked wrongly as a pre-release or not")
    with tempfile.TemporaryDirectory() as directory:
        compare_assets(release, assets(dist, v, Path(directory)))
    print(f"GitHub, npm and PyPI serve what was built for {tag}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("preflight", "verify-dist", "gate", "draft", "npm", "pypi-pending",
                 "publish-release", "verify-published"):
        command = commands.add_parser(name)
        command.add_argument("--dist", type=Path, default=ROOT / "dist")
        if name in ("gate", "npm"):
            command.add_argument("--mode", default="trusted")
        if name == "npm":
            command.add_argument("--tag", required=True, help="npm dist-tag")
        if name == "pypi-pending":
            command.add_argument("directory", type=Path)
        if name == "publish-release":
            command.add_argument("--latest", choices=("true", "false"), required=True)
    args = parser.parse_args()
    if args.command == "preflight":
        preflight()
        return
    v = version.current()
    # What gate saw is what every later job must still have.
    if wanted := os.environ.get("DIST_SUMS"):
        if sha256((args.dist / "SHA256SUMS").read_bytes()) != wanted:
            raise Refused("SHA256SUMS is not the one that was verified")
    if args.command == "verify-dist":
        verify_dist(args.dist, v)
        print(f"{len(expected(v))} files of {v} verified")
    elif args.command == "gate":
        gate(args.dist, v, args.mode or "trusted")
    elif args.command == "draft":
        draft(args.dist, v)
    elif args.command == "npm":
        publish_npm(args.dist, v, args.mode or "trusted", args.tag)
    elif args.command == "pypi-pending":
        missing = pypi_missing(args.dist, v)
        args.directory.mkdir(parents=True, exist_ok=True)
        for name in missing:
            shutil.copy(args.dist / "python" / name, args.directory / name)
        output(count=str(len(missing)))
    elif args.command == "publish-release":
        publish_release(args.dist, v, args.latest == "true")
    elif args.command == "verify-published":
        verify_published(args.dist, v)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    main()
