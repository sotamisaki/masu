# Contributing

```sh
sh scripts/check.sh   # format, lint, types, licenses, tests, reproducibility, layout
```

- A change that alters output bytes (dependencies, themes, emitter) is expected
  to change the hashes; say so in the changelog.
- Look at the rendered pages for layout changes; a passing exit code proves
  little.
- Never make unsupported input disappear silently; report it.
- Keep dependencies few, and run `scripts/licenses.py` after changing them.
