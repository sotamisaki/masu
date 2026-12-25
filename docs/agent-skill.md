# Agent Skill and portable AI bundle

## Skill

[`skills/masu/SKILL.md`](../skills/masu/SKILL.md) tells an agent how to
install Masu, what Markdown it accepts, how to build and verify, and how to
react to each error. It names no particular AI provider. Copy the directory to
your agent's skills folder.

## Bundle

`python3 scripts/bundle.py` writes `masu-<version>-ai-bundle-linux.zip`:
static Linux executables for x86-64 and arm64, `setup.sh`, the Skill, these
docs, examples, themes, licenses and `SHA256SUMS`. Upload it to an assistant that
has a Linux code sandbox and point it at `START_HERE.md`.

It needs no network, root, Chromium, Docker or system packages. It **has not
been tried inside ChatGPT** or any other hosted assistant; whether a given
sandbox allows uploading and running a 100 MB executable is up to that service.
Verify it with the steps in [`bundle/START_HERE.md`](../bundle/START_HERE.md).
