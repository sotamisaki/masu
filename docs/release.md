# Releasing

Pushing a tag `vX.Y.Z` on a commit of `main` publishes that version to GitHub
Releases, npm and PyPI through [`release.yml`](../.github/workflows/release.yml).
Nothing else publishes: not a push, a pull request or a manual run.

Nothing has been released yet. The settings under [First release](#first-release)
have to be made once, by hand.

## What a release holds

| Where | What |
|---|---|
| GitHub Release | six archives, the AI bundle (Linux x86_64 and aarch64), six wheels, seven npm tarballs, `LICENSE`, `THIRD_PARTY_LICENSES`, `SHA256SUMS` |
| npm | `masu` and `masu-{darwin,linux,win32}-{x64,arm64}` |
| PyPI | `masu`: six wheels, no source distribution |

crates.io and Homebrew are not published automatically; see
[Not automated](#not-automated).

## Releasing a version

```sh
git switch main && git pull --ff-only
# What changed must be in CHANGELOG.md, under "## Unreleased".
python3 scripts/version.py set 0.2.0 --date "$(date +%F)"   # writes every copy
sh scripts/check.sh
git commit -am "chore: release version 0.2.0 to registries" && git push
# Wait for CI on main to pass for this commit.
git tag v0.2.0 && git push origin v0.2.0
```

`version.py set` writes the version into every file that holds it, and `--date`
dates the entry headed `## Unreleased` or `## 0.2.0 ...`. The source of the version is
`[workspace.package] version` in `Cargo.toml`; `version.py check` fails when a
copy differs, and runs with the script tests.

Before an important tag, run CI by hand (`gh workflow run ci.yml`): it does
what the release will do up to publishing, from nothing, and installs the
packages on all six targets.

### Pre-releases

The forms are `X.Y.Z-alpha.N`, `-beta.N` and `-rc.N`; anything else is refused,
because PyPI could not spell it.

| Tag | npm dist-tag | PyPI version | GitHub |
|---|---|---|---|
| `v0.2.0-beta.1` | `beta` | `0.2.0b1` | pre-release |
| `v1.0.0-rc.1` | `rc` | `1.0.0rc1` | pre-release |
| `v1.0.0` | `latest` | `1.0.0` | latest |

`npm install masu` and `pip install masu` keep giving the last stable version.
Ask for a pre-release with `npm install masu@beta` or `pip install --pre masu`.
A fix to an older line (`v0.1.1` after `v0.2.0`) goes to the npm tag
`release-0.1` and is not marked latest on GitHub. npm points `latest` at the
first version a package ever has, so make the first release a stable one.

## What the workflow does

1. **preflight**: the tag matches every copy of the version, the changelog entry
   is dated, the commit is on `main` and CI passed for it there.
2. **build**: all of `ci.yml` without any cache: lint, tests and reproducibility
   on six targets, identical PDF bytes across them, layout rules, packaging,
   and installation of the packages on each target. A tag starts no other build.
3. **gate**: all six executables are in every kind of package and match their
   names, checksums and metadata agree, and no registry holds anything else
   under this version.
4. **attest**: GitHub records which run and commit built the files.
5. **draft**: a draft GitHub Release with every file.
6. **npm** and **pypi**: the six platform packages, then `masu` once they are
   served; the wheels PyPI lacks. The tarballs and wheels are the ones that were
   tested, not rebuilt.
7. **github-release**: the draft is published.
8. **verify** and **install**: the hashes and provenance the three places serve
   are compared with the build, and the packages are installed from them on six
   runners.

## First release

Do all of this before pushing the first tag. Check that the names are still free
(`npm view masu`, `npm view masu-linux-x64`, and so on; `pip index versions
masu`): all seven npm names and `masu` on PyPI were unused on 2026-12-26.

### GitHub

Under **Settings → Environments**, create these, each limited to tags matching
`v*` ("Deployment branches and tags → Selected"), and add yourself as required
reviewer where you want a pause before publishing:

| Environment | Holds |
|---|---|
| `npm` | nothing |
| `npm-bootstrap` | the secret `NPM_BOOTSTRAP_TOKEN`, for the first release only |
| `pypi` | nothing |

Recommended, under **Settings → Rules**: a tag ruleset on `v*` that restricts
creation to maintainers and blocks updates and deletion; branch protection on
`main` that requires CI. Under **Settings → General → Releases**, turn on
immutable releases if offered: the workflow publishes from a complete draft, so
it works with them.

### PyPI

Sign in, enable two-factor authentication, and under
**Your account → Publishing** add a *pending publisher*:

| Field | Value |
|---|---|
| PyPI project name | `masu` |
| Owner | `sotamisaki` |
| Repository name | `masu` |
| Workflow name | `release.yml` |
| Environment name | `pypi` |

The first upload creates the project. A pending publisher does not reserve the
name until then. No token is ever needed.

### npm

npm can trust a workflow only for a package that exists, so the first version is
*staged* with a short-lived token and approved by you. Since a token can no
longer publish directly from January 2027, this uses one that can only stage.

1. Enable two-factor authentication on the npm account.
2. Create a granular access token: **Read and write (stage only)**, all
   packages (the packages do not exist yet), expiry of a few days, without
   bypassing two-factor authentication.
3. Save it as the secret `NPM_BOOTSTRAP_TOKEN` of the environment
   `npm-bootstrap`.
4. Set the repository variable (not an environment variable)
   `NPM_PUBLISH_MODE` to `bootstrap`:
   `gh variable set NPM_PUBLISH_MODE --body bootstrap`.
5. Push the tag. When the `npm-bootstrap` job says so, approve the six platform
   packages under **Staged Packages** on npmjs.com. Once npm serves them it
   stages `masu`; approve that too. It waits 90 minutes for each.
6. Afterwards: `gh variable delete NPM_PUBLISH_MODE`, delete the secret, and
   revoke the token on npmjs.com.

The staged packages carry provenance like later ones. npm shows a placeholder
version `0.0.0-stage` for a package that was first staged.

### npm trusted publishing, for every later release

For **each of the seven packages**, under **Settings → Trusted Publisher →
GitHub Actions**:

| Field | Value |
|---|---|
| Organization or user | `sotamisaki` |
| Repository | `masu` |
| Workflow filename | `release.yml` |
| Environment name | `npm` |
| Allowed actions | `npm publish` |

The same can be done from a terminal with `npm trust github` (see
`npm help trust`). npm does not check these values when they are saved, and **a
configuration not used within two days expires**: set it up shortly before the
second release, or delete and recreate it then. Once it has worked, choose
**Require two-factor authentication and disallow tokens** under each package's
publishing access.

## When a release fails

Publishing to three places is not atomic. What matters:

- Use **Re-run failed jobs**. It keeps the files of the run; every step compares
  what is already published with them and continues with what is missing.
- Do **not** use "Re-run all jobs" or move the tag once anything is published:
  a new build may differ by some bytes, and the workflow will then refuse.
- The GitHub Release stays a draft until npm and PyPI are done.
- Run artifacts are kept for 90 days unless the repository says otherwise.

| What happened | What to do |
|---|---|
| Failure before `draft` | Nothing is public. Fix, delete the tag (`git push origin :v0.2.0`), tag again. |
| Network or registry outage while publishing | Re-run failed jobs. |
| Approval not given in time (first release) | Approve what is staged on npmjs.com, then re-run failed jobs. |
| Some files are published, and the fix needs a new commit | Release the next version. Mark the partial one: `npm deprecate`, PyPI "yank", delete the draft release. |
| "already on npm/PyPI with other contents" | Someone or an earlier build published this version. Nothing can replace it: release the next version. |
| A trusted publishing error (`ENEEDAUTH`, `E403`, PyPI "invalid publisher") | Compare the settings with the tables above, including the environment name. The workflow never falls back to a token. |
| A draft holds a file with other contents | Delete the draft and re-run failed jobs. |

The workflow never deletes, unpublishes or overwrites anything that is public.

Only one release runs at a time. GitHub keeps one more waiting; pushing a third
tag cancels the waiting run.

## Verifying a release

```sh
# Files downloaded from the GitHub Release
sha256sum --check --ignore-missing SHA256SUMS      # or: shasum -a 256 -c
gh attestation verify masu-0.1.0-x86_64-unknown-linux-musl.tar.gz \
  --repo sotamisaki/masu --signer-workflow sotamisaki/masu/.github/workflows/release.yml \
  --source-ref refs/tags/v0.1.0

# npm: registry signatures and provenance of what a project installed
npm audit signatures

# PyPI: the attestation of one wheel
curl -s https://pypi.org/integrity/masu/0.1.0/<wheel file name>/provenance
```

The three records differ. A **GitHub artifact attestation** says which workflow,
commit and run produced a file with a given SHA-256, wherever it was downloaded
from. **npm provenance** says the same about a tarball on the npm registry, which
also signs it. A **PyPI attestation** says which repository and workflow
uploaded a wheel. None of them says the software is free of faults.

## Not automated

- **crates.io:** `masu-cli` enables `bundled-fonts`, but the font files (tens of
  MB) are not in the crate and exceed the registry's size limit, so
  `cargo install masu-cli` cannot work. The library without that feature can be
  published by hand (`cargo publish -p masu`). `masu` was free on crates.io on
  2026-12-25.
- **Homebrew:** fill the version and hashes from `SHA256SUMS` into
  [`packaging/homebrew/masu.rb`](../packaging/homebrew/masu.rb) in a tap.
- **Limits to watch:** a release adds about 320 MB to PyPI, whose default limit
  is 10 GB for a project.
- **CSL styles:** see [licenses](licenses.md).
