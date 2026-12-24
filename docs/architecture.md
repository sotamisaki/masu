# Architecture

```
Markdown + masu.toml + front matter + caller settings
  parse.rs   comrak → intermediate representation (ir.rs); math.rs converts LaTeX
  theme.rs   built-in or project theme, default settings
  emit.rs    IR → Typst source
  world.rs   in-memory Typst World: only the files compile.rs put there
  compile.rs Typst layout → PDF; manifest.rs records inputs
  files.rs   atomic writes and verification
```

`crates/masu` is the whole implementation. `crates/masu-cli` adds the
command line and the MCP server. The Python and JavaScript packages run that
executable; there is no second renderer.

## Decisions

- **Typst as a library, pinned exactly.** Compared with shipping the `typst`
  executable, it needs one process and lets Masu decide every byte the
  compiler can read. The cost is a slow build and a roughly 70 MB executable.
- **Own Markdown → IR → Typst, using comrak.** The `cmarker` + `mitex` Typst
  packages were prototyped and rejected: they are downloaded at run time and
  report errors without Markdown line numbers.
- **Own strict math converter** covering a documented subset, so that nothing is
  silently mistranslated.
- **Fonts inside the executable** and no system fonts, for identical output
  across machines.
- **No PDF engine of our own.**
