// JavaScript API for Masu. Every function runs the platform executable, so
// output is byte-identical to the command line.
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import { resolve as resolvePath } from "node:path";

const require = createRequire(import.meta.url);

/** The executable to run: $MASU_BINARY or the installed platform package. */
export function binaryPath() {
  if (process.env.MASU_BINARY) return process.env.MASU_BINARY;
  const name = `masu-${process.platform}-${process.arch}`;
  const file = process.platform === "win32" ? "masu.exe" : "masu";
  try {
    return require.resolve(`${name}/bin/${file}`);
  } catch {
    throw new Error(
      `masu: ${name} is not installed. Reinstall with optional dependencies enabled, ` +
        "or set MASU_BINARY to a Masu executable.",
    );
  }
}

export class MasuError extends Error {
  constructor(exitCode, diagnostics) {
    super(diagnostics.map((d) => `${d.code}: ${d.message}`).join("; ") || `exit ${exitCode}`);
    this.name = "MasuError";
    this.exitCode = exitCode;
    this.diagnostics = diagnostics;
  }
}

function run(args, { stdin, cwd, signal, allow = [0] } = {}) {
  return new Promise((resolve, reject) => {
    const child = spawn(binaryPath(), ["--json", ...args], { cwd, signal, windowsHide: true });
    const out = [];
    const err = [];
    child.stdout.on("data", (d) => out.push(d));
    child.stderr.on("data", (d) => err.push(d));
    child.on("error", reject);
    // The process may exit before reading all of stdin.
    child.stdin.on("error", () => {});
    child.stdin.end(stdin ?? "");
    child.on("close", (code) => {
      let payload;
      try {
        payload = JSON.parse(Buffer.concat(out).toString("utf8"));
      } catch {
        const message = Buffer.concat(err).toString("utf8").trim() || "masu produced no result";
        return reject(new MasuError(code, [{ severity: "error", code: "crash", message }]));
      }
      if (!allow.includes(code)) return reject(new MasuError(code, payload.diagnostics ?? []));
      resolve({ code, payload });
    });
  });
}

function inputArgs({ source, markdown, theme, settings, root, sourceDateEpoch }) {
  if (source !== undefined && markdown !== undefined) {
    throw new TypeError("pass either source or markdown, not both");
  }
  const args = [];
  if (theme !== undefined) args.push(`--theme=${theme}`);
  // JSON scalars and arrays are also valid TOML values.
  for (const [k, v] of Object.entries(settings ?? {})) args.push(`--set=${k}=${JSON.stringify(v)}`);
  if (root !== undefined) args.push(`--root=${root}`);
  if (sourceDateEpoch !== undefined) args.push(`--source-date-epoch=${Math.trunc(sourceDateEpoch)}`);
  if (markdown !== undefined) args.push("-");
  else if (source !== undefined) args.push("--", source);
  return args;
}

export async function build(options = {}) {
  const args = ["build"];
  if (options.output !== undefined) args.push(`--output=${options.output}`);
  if (options.manifest === false) args.push("--no-manifest");
  args.push(...inputArgs(options));
  const { payload } = await run(args, { stdin: options.markdown, cwd: options.cwd, signal: options.signal });
  // Paths are relative to where the executable ran, not to this process.
  const at = (p) => (p && options.cwd !== undefined ? resolvePath(options.cwd, p) : p);
  const { output, manifest } = payload.result;
  return { ...payload.result, output: at(output), manifest: at(manifest), warnings: payload.diagnostics };
}

export async function check(options = {}) {
  const args = ["check", ...inputArgs({ ...options, sourceDateEpoch: undefined })];
  const { payload } = await run(args, { stdin: options.markdown, cwd: options.cwd, signal: options.signal });
  return { pages: payload.result.pages, warnings: payload.diagnostics };
}

/** A mismatch resolves with `ok: false`; it is not an exception. */
export async function verify(pdf, options = {}) {
  const args = ["verify"];
  if (options.manifest !== undefined) args.push(`--manifest=${options.manifest}`);
  if (options.rebuild) args.push("--rebuild");
  if (options.root !== undefined) args.push(`--root=${options.root}`);
  args.push("--", pdf);
  const { payload } = await run(args, { cwd: options.cwd, signal: options.signal, allow: [0, 3] });
  return payload.result;
}

export async function themes() {
  const { payload } = await run(["themes"]);
  return payload.result.themes;
}
