# Masu portable bundle

This archive produces PDF from Markdown on 64-bit Linux without network access,
installation or administrator rights. Fonts, themes and the typesetting engine
are inside the executable.

## For an AI agent

```sh
sh setup.sh                       # verifies checksums, runs a self-test
```

The last line it prints is the path of the executable. Then read
`skills/masu/SKILL.md` and, for example:

```sh
BIN=$(sh setup.sh | tail -n 1)
"$BIN" build examples/features/paper.md -o /tmp/features.pdf
# the PDF is outside the project, so say where the project is:
"$BIN" verify /tmp/features.pdf --root examples/features --rebuild
```

If the archive was unpacked with a tool that dropped file permissions, `sh
setup.sh` still works. If the directory is mounted `noexec`, the script copies
the executable to `$TMPDIR`.

## What has and has not been verified

The Linux executables are statically linked. Which environments they have been
run in is recorded in `docs/reproducibility.md`. **They have not been run inside
ChatGPT.** Treat success there as unconfirmed until `sh setup.sh` reports
`self-test: ok`, and check the first PDF you produce by looking at it.

To confirm it in your environment:

1. Upload the zip and ask the assistant to unpack it and run `sh setup.sh`.
2. Check the output shows `self-test: ok`.
3. Ask it to build `examples/japanese/paper.md` and show the pages.
4. Compare the SHA-256 it reports with the one in `docs/reproducibility.md`.
