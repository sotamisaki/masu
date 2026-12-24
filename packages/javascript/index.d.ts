export interface Diagnostic {
  severity: "error" | "warning";
  /** Stable identifier such as `missing-reference`. */
  code: string;
  message: string;
  file?: string;
  line?: number;
  hint?: string;
}

export class MasuError extends Error {
  /** 1 document, 2 usage, 4 I/O. */
  readonly exitCode: number;
  readonly diagnostics: Diagnostic[];
}

export interface InputOptions {
  /** Markdown file. Omit both this and `markdown` to use masu.toml. */
  source?: string;
  /** Markdown text. */
  markdown?: string;
  theme?: string;
  /** Any setting, with the names used in front matter. */
  settings?: Record<string, string | number | boolean | string[]>;
  root?: string;
  cwd?: string;
  signal?: AbortSignal;
}

export interface BuildOptions extends InputOptions {
  output?: string;
  /** Write `<output>.manifest.json` (default true). */
  manifest?: boolean;
  sourceDateEpoch?: number;
}

export interface BuildResult {
  output: string;
  manifest: string | null;
  pages: number;
  bytes: number;
  sha256: string;
  warnings: Diagnostic[];
}

export interface CheckResult {
  pages: number;
  warnings: Diagnostic[];
}

export interface VerifyOptions {
  manifest?: string;
  rebuild?: boolean;
  root?: string;
  cwd?: string;
  signal?: AbortSignal;
}

export interface VerifyResult {
  ok: boolean;
  rebuilt: boolean;
  checks: { name: string; ok: boolean; detail?: string }[];
}

export function binaryPath(): string;
export function build(options?: BuildOptions): Promise<BuildResult>;
export function check(options?: InputOptions): Promise<CheckResult>;
export function verify(pdf: string, options?: VerifyOptions): Promise<VerifyResult>;
export function themes(): Promise<{ name: string; description: string }[]>;
