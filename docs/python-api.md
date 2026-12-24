# Python API

The wheel contains the `masu` executable and a thin wrapper that runs it, so
output is byte-identical to the command line. Python 3.9+. No dependencies. Not
on PyPI yet: `pip install dist/python/masu-0.1.0-*<your platform>.whl`.

```python
import masu

result = masu.build("paper.md", "paper.pdf", theme="report",
                         settings={"columns": 2, "toc": True})
print(result.pages, result.sha256, result.warnings)

masu.check(markdown="# Title\n\nText.")
assert masu.verify("paper.pdf", rebuild=True).ok
```

Functions: `build`, `check`, `verify`, `themes`, `version`, `binary_path`.
Failures raise `MasuError` with `exit_code` and `diagnostics`. A
verification mismatch is a result with `ok == False`, not an exception.
`MASU_BINARY` selects another executable. `python -m masu` and the
`masu` script run the CLI.
