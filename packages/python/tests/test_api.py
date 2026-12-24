"""Run against an installed wheel: python -m unittest discover -s packages/python/tests"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import masu


class Api(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)

    def test_build_check_verify(self):
        (self.dir / "-odd name.md").write_text("# Title 見出し\n\n$x^2$\n", encoding="utf-8")
        result = masu.build("-odd name.md", "out.pdf", theme="minimal",
                                 settings={"title": "a=b \"q\"", "toc": True}, cwd=self.dir)
        self.assertEqual(result.pages, 1)
        self.assertTrue(result.manifest.is_file())
        self.assertTrue(masu.verify("out.pdf", rebuild=True, cwd=self.dir).ok)
        (self.dir / "out.pdf").write_bytes(b"tampered")
        self.assertFalse(masu.verify("out.pdf", cwd=self.dir).ok)

    def test_markdown_input_matches_itself(self):
        a = masu.build(markdown="x", output="a.pdf", cwd=self.dir)
        b = masu.build(markdown="x", output="b.pdf", cwd=self.dir)
        self.assertEqual(a.sha256, b.sha256)

    def test_errors_are_structured(self):
        with self.assertRaises(masu.MasuError) as caught:
            masu.check(markdown="@fig:none", cwd=self.dir)
        self.assertEqual(caught.exception.exit_code, 1)
        self.assertEqual(caught.exception.diagnostics[0].code, "missing-reference")

    def test_versions_and_cli(self):
        self.assertEqual(masu.version(), masu.__version__)
        self.assertEqual(len(masu.themes()), 4)
        out = subprocess.run([sys.executable, "-m", "masu", "--version"], capture_output=True, check=True)
        self.assertIn(masu.__version__.encode(), out.stdout)


if __name__ == "__main__":
    unittest.main()
