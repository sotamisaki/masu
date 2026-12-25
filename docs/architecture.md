# Architecture

```
Markdown + masu.toml + front matter + caller settings
  parse.rs   comrak → intermediate representation (ir.rs); math.rs converts LaTeX
  theme.rs   built-in or project theme, default settings
  diagram.rs Mermaid → SVG with merman, measured with the document fonts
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
  compiler can read. The cost is a slow build and a roughly 90 MB executable.
- **Own Markdown → IR → Typst, using comrak.** The `cmarker` + `mitex` Typst
  packages were prototyped and rejected: they are downloaded at run time and
  report errors without Markdown line numbers.
- **Own strict math converter** covering a documented subset, so that nothing is
  silently mistranslated.
- **Fonts inside the executable** and no system fonts, for identical output
  across machines.
- **Mermaid through merman, inside the process.** mermaid.js would need a
  browser. `mermaid-rs-renderer` was rejected because it measures text with the
  system fonts, so its output depends on the machine. merman raised the minimum
  Rust version to 1.95.
- **No PDF engine of our own.**
