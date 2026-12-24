# Quick start

1. [Install](installation.md) Masu and check it: `masu doctor`.
2. Create a project:

   ```sh
   masu init mydoc
   ```

   This writes `masu.toml`, `paper.md` and `references.bib`, and refuses to
   overwrite any of them.
3. Validate, build, verify:

   ```sh
   masu check  mydoc/paper.md
   masu build  mydoc/paper.md
   masu verify mydoc/paper.pdf --rebuild
   ```
4. Try another layout: `masu build mydoc/paper.md --theme report -o report.pdf`.

Keep `paper.pdf.manifest.json` next to the PDF if you want others to be able to
verify it. Larger examples are in [`examples/`](../examples).
