import assert from "node:assert/strict";
import { access, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { isAbsolute, join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

// MASU_PACKAGE points at an installed copy when testing the packed tarballs.
// An absolute Windows path is not something `import` accepts.
const installed = process.env.MASU_PACKAGE ?? "../index.js";
const { build, check, verify, themes, MasuError } = await import(
  isAbsolute(installed) ? pathToFileURL(installed).href : installed
);

test("build, verify and structured errors", async (t) => {
  const cwd = await mkdtemp(join(tmpdir(), "masu-js-"));
  t.after(() => rm(cwd, { recursive: true, force: true }));
  await writeFile(join(cwd, "a b.md"), "# Title 見出し\n\n$x^2$\n");

  const result = await build({ source: "a b.md", output: "out.pdf", theme: "minimal", settings: { toc: true }, cwd });
  assert.equal(result.pages, 1);
  await access(result.output);
  await access(result.manifest);
  assert.equal((await verify("out.pdf", { rebuild: true, cwd })).ok, true);
  await writeFile(join(cwd, "out.pdf"), "tampered");
  assert.equal((await verify("out.pdf", { cwd })).ok, false);

  const a = await build({ markdown: "x", output: "a.pdf", cwd });
  const b = await build({ markdown: "x", output: "b.pdf", cwd });
  assert.equal(a.sha256, b.sha256);

  await assert.rejects(check({ markdown: "@fig:none", cwd }), (error) => {
    assert.ok(error instanceof MasuError);
    assert.equal(error.exitCode, 1);
    assert.equal(error.diagnostics[0].code, "missing-reference");
    return true;
  });
  assert.equal((await themes()).length, 4);
});
