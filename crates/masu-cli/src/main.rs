mod mcp;

use clap::{Args, Parser, Subcommand};
use masu::{BuildOptions, Diagnostic, Error, ErrorKind, Request, Settings};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const EXIT_DOCUMENT: u8 = 1;
const EXIT_USAGE: u8 = 2;
const EXIT_VERIFY: u8 = 3;
const EXIT_IO: u8 = 4;

#[derive(Parser)]
#[command(name = "masu", version, about = "Reproducible documents, anywhere.")]
struct Cli {
    /// Print one JSON object on stdout instead of human-readable text
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create masu.toml, paper.md and references.bib
    Init {
        #[arg(default_value = ".")]
        directory: PathBuf,
    },
    /// Compile Markdown to PDF
    Build {
        #[command(flatten)]
        input: Input,
        /// Output PDF (default: [document] output, else the source with .pdf)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Do not write <output>.manifest.json
        #[arg(long)]
        no_manifest: bool,
    },
    /// Validate a document without writing anything
    Check {
        #[command(flatten)]
        input: Input,
    },
    /// Check a PDF against its build manifest
    Verify {
        pdf: PathBuf,
        /// Manifest file (default: <pdf>.manifest.json)
        #[arg(long)]
        manifest: Option<PathBuf>,
        /// Also compile the sources again and compare the bytes
        #[arg(long)]
        rebuild: bool,
        /// Project root, if it is not the one recorded in the manifest
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// List the built-in themes
    Themes,
    /// Report versions, platform and fonts, and run a self-test
    Doctor,
    /// Serve the Model Context Protocol on stdin/stdout
    Mcp {
        /// Directory the tools may read and write
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

#[derive(Args)]
struct Input {
    /// Markdown file, or `-` for stdin (default: [document] source)
    source: Option<PathBuf>,
    /// Configuration file (default: nearest masu.toml)
    #[arg(long)]
    config: Option<PathBuf>,
    /// Directory outside which nothing is read
    #[arg(long)]
    root: Option<PathBuf>,
    /// academic, report, minimal, specification, or a theme directory
    #[arg(long)]
    theme: Option<String>,
    #[arg(long)]
    paper: Option<String>,
    #[arg(long)]
    columns: Option<u8>,
    #[arg(long)]
    language: Option<String>,
    #[arg(long)]
    bibliography: Option<String>,
    /// CSL style name or .csl file
    #[arg(long)]
    csl: Option<String>,
    /// Override any setting, e.g. --set font_size=11pt --set toc=true
    #[arg(long = "set", value_name = "KEY=VALUE")]
    set: Vec<String>,
    /// Extra font directory inside the root (repeatable)
    #[arg(long = "font-dir")]
    font_dirs: Vec<PathBuf>,
    /// Document timestamp when no date is given (default: $SOURCE_DATE_EPOCH)
    #[arg(long)]
    source_date_epoch: Option<i64>,
}

impl Input {
    fn request(self) -> Result<Request, Error> {
        let mut table = serde_json::Map::new();
        for pair in &self.set {
            let (key, raw) = pair.split_once('=').ok_or_else(|| {
                Error::usage("invalid-argument", format!("--set expects KEY=VALUE, got `{pair}`"))
            })?;
            // Accept TOML values (true, 2, ["a"]) and treat anything else as a string.
            let value = toml::from_str::<toml::Table>(&format!("v = {raw}"))
                .ok()
                .and_then(|mut t| t.remove("v"))
                .filter(|v| !matches!(v, toml::Value::Datetime(_) | toml::Value::Float(_)))
                .and_then(|v| serde_json::to_value(v).ok())
                .unwrap_or_else(|| Value::String(raw.to_string()));
            table.insert(key.to_string(), value);
        }
        let known = serde_json::to_value(Settings {
            theme: self.theme,
            paper: self.paper,
            columns: self.columns,
            language: self.language,
            bibliography: self.bibliography,
            citation_style: self.csl,
            ..Settings::default()
        })
        .expect("settings serialize");
        table.extend(known.as_object().cloned().unwrap_or_default());
        let mut unknown = Vec::new();
        let overrides: Settings =
            serde_ignored::deserialize(Value::Object(table), |p| unknown.push(p.to_string()))
                .map_err(|e| Error::usage("invalid-argument", format!("--set: {e}")))?;
        if !unknown.is_empty() {
            return Err(Error::usage(
                "invalid-argument",
                format!("--set: unknown setting `{}`", unknown.join(", ")),
            ));
        }

        let source_date_epoch =
            match self.source_date_epoch {
                Some(e) => Some(e),
                None => match std::env::var("SOURCE_DATE_EPOCH") {
                    Ok(v) if !v.is_empty() => Some(v.parse().map_err(|_| {
                        Error::usage("invalid-argument", "SOURCE_DATE_EPOCH must be an integer")
                    })?),
                    _ => None,
                },
            };
        let mut markdown = None;
        let mut source = self.source;
        if source.as_deref() == Some(Path::new("-")) {
            let mut text = String::new();
            std::io::stdin()
                .take(8 * 1024 * 1024 + 1)
                .read_to_string(&mut text)
                .map_err(|e| Error::io(format!("cannot read stdin: {e}")))?;
            markdown = Some(text);
            source = None;
        }
        Ok(Request {
            source,
            markdown,
            config: self.config,
            root: self.root,
            overrides,
            font_dirs: self.font_dirs,
            source_date_epoch,
        })
    }
}

/// What a command produced: JSON for `--json`, text for people.
struct Success {
    result: Value,
    text: String,
    warnings: Vec<Diagnostic>,
    code: u8,
}

fn success(result: Value, text: String) -> Success {
    Success { result, text, warnings: Vec::new(), code: 0 }
}

const TEMPLATES: [(&str, &str); 3] = [
    ("masu.toml", include_str!("../templates/masu.toml")),
    ("paper.md", include_str!("../templates/paper.md")),
    ("references.bib", include_str!("../templates/references.bib")),
];

fn init(directory: &Path) -> Result<Success, Error> {
    std::fs::create_dir_all(directory).map_err(|e| Error::io(e.to_string()))?;
    if let Some((name, _)) = TEMPLATES.iter().find(|(n, _)| directory.join(n).symlink_metadata().is_ok()) {
        return Err(Error::usage(
            "already-exists",
            format!("{} already exists; nothing was written", directory.join(name).display()),
        ));
    }
    let mut written = Vec::new();
    for (name, content) in TEMPLATES {
        let path = directory.join(name);
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .and_then(|mut f| f.write_all(content.as_bytes()))
            .map_err(|e| Error::io(format!("cannot write {}: {e}", path.display())))?;
        written.push(path);
    }
    let text = format!(
        "Created {}\nNext: masu build {}",
        written.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "),
        directory.join("paper.md").display()
    );
    Ok(success(json!({ "created": written }), text))
}

fn doctor() -> Result<Success, Error> {
    let env = masu::environment();
    let request = Request {
        markdown: Some("# Self-test 自己診断\n\nText with *emphasis* and $E = mc^2$.\n".into()),
        root: Some(std::env::temp_dir()),
        ..Request::default()
    };
    // The self-test must not pick up a masu.toml above the temporary directory.
    let first = masu::compile(&request)?;
    let second = masu::compile(&request)?;
    let deterministic = first.pdf == second.pdf;
    let text = format!(
        "masu {}\ntypst {}, comrak {}\ntarget {}\nfonts: {}\nself-test: ok ({} page, {})",
        env.masu_version,
        env.renderer.typst,
        env.renderer.comrak,
        env.platform.target,
        env.font_families.join(", "),
        first.pages,
        if deterministic { "repeat build identical" } else { "REPEAT BUILD DIFFERS" },
    );
    let mut s = success(json!({ "environment": env, "self_test": { "ok": deterministic } }), text);
    s.code = if deterministic { 0 } else { EXIT_VERIFY };
    Ok(s)
}

fn run(command: Command) -> Result<Success, Error> {
    match command {
        Command::Init { directory } => init(&directory),
        Command::Build { input, output, no_manifest } => {
            let options = BuildOptions { output, manifest: no_manifest.then_some(false) };
            let report = masu::build(&input.request()?, &options)?;
            let text = format!(
                "{} ({} page{}, {} bytes)\nsha256 {}",
                report.output.display(),
                report.pages,
                if report.pages == 1 { "" } else { "s" },
                report.bytes,
                report.sha256
            );
            let warnings = report.warnings.clone();
            let mut s = success(serde_json::to_value(report).expect("report serializes"), text);
            s.warnings = warnings;
            Ok(s)
        }
        Command::Check { input } => {
            let out = masu::compile(&input.request()?)?;
            let text = format!("ok: {} page(s), {} warning(s)", out.pages, out.warnings.len());
            let mut s = success(json!({ "pages": out.pages }), text);
            s.warnings = out.warnings;
            Ok(s)
        }
        Command::Verify { pdf, manifest, rebuild, root } => {
            let report = masu::verify(&pdf, manifest.as_deref(), rebuild, root.as_deref())?;
            let mut text: Vec<String> = report
                .checks
                .iter()
                .map(|c| {
                    let detail = c.detail.as_ref().map_or(String::new(), |d| format!(": {d}"));
                    format!("{} {}{detail}", if c.ok { "ok  " } else { "FAIL" }, c.name)
                })
                .collect();
            text.push(if report.ok { "verified".into() } else { "verification failed".into() });
            let code = if report.ok { 0 } else { EXIT_VERIFY };
            let mut s = success(serde_json::to_value(report).expect("report serializes"), text.join("\n"));
            s.code = code;
            Ok(s)
        }
        Command::Themes => {
            let themes = masu::themes();
            let text = themes
                .iter()
                .map(|t| format!("{:14} {}", t.name, t.description))
                .collect::<Vec<_>>()
                .join("\n");
            Ok(success(json!({ "themes": themes }), text))
        }
        Command::Doctor => doctor(),
        Command::Mcp { root } => {
            mcp::serve(&root)?;
            Ok(success(Value::Null, String::new()))
        }
    }
}

fn name(command: &Command) -> &'static str {
    match command {
        Command::Init { .. } => "init",
        Command::Build { .. } => "build",
        Command::Check { .. } => "check",
        Command::Verify { .. } => "verify",
        Command::Themes => "themes",
        Command::Doctor => "doctor",
        Command::Mcp { .. } => "mcp",
    }
}

fn print_json(value: &Value) {
    let _ = writeln!(std::io::stdout(), "{value}");
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let wants_json = std::env::args().any(|a| a == "--json");
            if wants_json && e.use_stderr() {
                print_json(
                    &json!({ "ok": false, "diagnostics": [Diagnostic::error("invalid-argument", e.to_string())] }),
                );
                return ExitCode::from(EXIT_USAGE);
            }
            e.exit();
        }
    };
    let as_json = cli.json;
    let command = name(&cli.command);
    let is_mcp = command == "mcp";
    match run(cli.command) {
        // The MCP transport owns stdout.
        Ok(_) if is_mcp => ExitCode::SUCCESS,
        Ok(s) => {
            if as_json {
                print_json(
                    &json!({ "ok": s.code == 0, "command": command, "result": s.result, "diagnostics": s.warnings }),
                );
            } else {
                for w in &s.warnings {
                    eprintln!("{w}");
                }
                let _ = writeln!(std::io::stdout(), "{}", s.text);
            }
            ExitCode::from(s.code)
        }
        Err(e) => {
            if as_json && !is_mcp {
                print_json(
                    &json!({ "ok": false, "command": command, "error": e.kind, "diagnostics": e.diagnostics }),
                );
            } else {
                eprintln!("{e}");
            }
            ExitCode::from(match e.kind {
                ErrorKind::Document => EXIT_DOCUMENT,
                ErrorKind::Usage => EXIT_USAGE,
                ErrorKind::Io => EXIT_IO,
            })
        }
    }
}
