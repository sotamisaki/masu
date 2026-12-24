# Masu for Python

Reproducible documents, anywhere. This wheel contains the `masu`
executable and a typed wrapper around it.

```python
import masu

result = masu.build("paper.md", "paper.pdf")
print(result.pages, result.sha256)

try:
    masu.check(markdown="See @fig:missing.\n")
except masu.MasuError as error:
    print(error.exit_code, error.diagnostics[0].code)

assert masu.verify("paper.pdf", rebuild=True).ok
```

Documentation: https://github.com/sotamisaki/masu
