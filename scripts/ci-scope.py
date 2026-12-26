#!/usr/bin/env python3
"""Whether a change needs release builds and packaging to be checked.

usage: ci-scope.py < changed-paths

Reads one path per line and prints `release=true` or `release=false`. Only the
paths listed here may skip them; anything else, and anything new, does not.

What they hold is checked without packaging: the engine and the themes by the
tests and the reproducibility comparison, the Python and JavaScript wrappers by
their tests against the development build. The bundle copies `docs`, `examples`
and the themes as files and nothing more.
"""
import re
import sys

SKIPPABLE = re.compile(
    r"""(?x)
    docs/.*
    | examples/.*
    | crates/[^/]+/(src|tests|themes)/.*
    | scripts/(bench|previews)\.py
    | scripts/(layout-check|jobs)\.py
    | scripts/(check|dev|examples|reproducibility)\.sh
    | scripts/themes\.tsv
    | scripts/tests/.*
    | (AGENTS|CHANGELOG|CONTRIBUTING|SECURITY|CODE_OF_CONDUCT)\.md
    | \.git(ignore|attributes)
    """
)


def release(paths):
    paths = [path for path in paths if path]
    # Nothing listed means the list could not be made.
    return not paths or not all(SKIPPABLE.fullmatch(path) for path in paths)


if __name__ == "__main__":
    print(f"release={'true' if release(sys.stdin.read().splitlines()) else 'false'}")
