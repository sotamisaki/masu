# Security model

Documents, images, bibliographies, CSL files and themes are untrusted input.

| Threat | Handling | Tested |
|---|---|---|
| Path traversal, absolute paths | resources resolve inside the project root | yes |
| Symlink escape | checked after canonicalisation | yes (Unix) |
| Network access / information leak through images | remote and `data:` URLs refused; no downloader; Typst packages disabled | yes |
| Code execution | Markdown cannot inject Typst; raw HTML refused; no external programs are started | yes |
| Unsafe links (`javascript:`, `file:`) | refused | yes |
| Huge input | source 8 MiB, asset 32 MiB, assets 256 MiB, 100 M pixels, nesting 64, 5000 pages | partly |
| Writing through a symlink | outputs are written to a new file and renamed | yes (Unix) |
| Malicious ZIP | Masu does not read archives | n/a |

## What is not covered

- **No CPU or memory quota.** A small hostile document, diagram or theme can
  still make
  Typst run for a long time or use much memory. Run untrusted input under your
  own time and memory limits.
- **Themes are code.** They cannot leave the sandbox, but they decide what
  appears on the page.
- **SVG and image decoders** are third-party code processing untrusted bytes.
- **Manifests are input to `verify`.** A manifest may name a project root above
  itself (but not your home directory or the disk root), so verifying a PDF from someone else can read files under that
  ancestor (they are hashed, and with `--rebuild` compiled in memory, where an
  error message may quote a few characters). Pass `--root` to fix the boundary.
- Root checks are made when a file is opened; a process that can modify the
  project during a build is outside this model.

No independent security audit has been done. See [SECURITY.md](../SECURITY.md)
to report a problem.
