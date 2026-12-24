//! Model Context Protocol server over stdio. Every path is confined to one root.

use masu::{BuildOptions, Error, ErrorKind, Request, Settings};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::transport::stdio;
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct DocumentArgs {
    /// Markdown file, relative to the server root.
    source: Option<String>,
    /// Markdown text, as an alternative to `source`.
    markdown: Option<String>,
    /// academic, report, minimal, specification, or a theme directory under the root.
    theme: Option<String>,
    /// Other settings, with the same names as in front matter (e.g. paper, columns, language).
    settings: Option<serde_json::Map<String, Value>>,
    /// Unix timestamp recorded when the document has no date.
    source_date_epoch: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct BuildArgs {
    #[serde(flatten)]
    document: DocumentArgs,
    /// PDF to write, relative to the server root. Defaults to the source with .pdf.
    output: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct VerifyArgs {
    /// PDF file, relative to the server root.
    pdf: String,
    /// Manifest; defaults to <pdf>.manifest.json.
    manifest: Option<String>,
    /// Also rebuild from the sources and compare.
    #[serde(default)]
    rebuild: bool,
}

#[derive(Clone)]
struct Server {
    root: PathBuf,
}

impl Server {
    /// An existing file, or a new file in an existing directory, under the root.
    fn path(&self, given: &str) -> Result<PathBuf, Error> {
        let full = self.root.join(given);
        let denied = || {
            Error::document("path-denied", format!("`{given}` is outside the server root or does not exist"))
        };
        let real = match std::fs::canonicalize(&full) {
            Ok(p) => p,
            Err(_) => {
                let parent =
                    std::fs::canonicalize(full.parent().ok_or_else(denied)?).map_err(|_| denied())?;
                parent.join(full.file_name().ok_or_else(denied)?)
            }
        };
        real.starts_with(&self.root).then_some(real).ok_or_else(denied)
    }

    fn request(&self, args: DocumentArgs) -> Result<Request, Error> {
        if args.source.is_some() && args.markdown.is_some() {
            return Err(Error::usage("invalid-argument", "give either `source` or `markdown`, not both"));
        }
        let mut table = args.settings.unwrap_or_default();
        if let Some(theme) = args.theme {
            table.insert("theme".into(), Value::String(theme));
        }
        let mut unknown = Vec::new();
        let overrides: Settings =
            serde_ignored::deserialize(Value::Object(table), |p| unknown.push(p.to_string()))
                .map_err(|e| Error::usage("invalid-argument", format!("settings: {e}")))?;
        if !unknown.is_empty() {
            return Err(Error::usage(
                "invalid-argument",
                format!("unknown setting `{}`", unknown.join(", ")),
            ));
        }
        Ok(Request {
            source: args.source.as_deref().map(|s| self.path(s)).transpose()?,
            markdown: args.markdown,
            root: Some(self.root.clone()),
            overrides,
            source_date_epoch: args.source_date_epoch,
            ..Request::default()
        })
    }
}

fn reply(result: Result<Value, Error>) -> CallToolResult {
    let (value, failed) = match result {
        Ok(v) => (v, false),
        Err(e) => (json!({ "ok": false, "error": e.kind, "diagnostics": e.diagnostics }), true),
    };
    let text = vec![ContentBlock::text(value.to_string())];
    let mut result = if failed { CallToolResult::error(text) } else { CallToolResult::success(text) };
    result.structured_content = Some(value);
    result
}

fn value<T: Serialize>(t: T) -> Value {
    serde_json::to_value(t).expect("serializable")
}

#[tool_router]
impl Server {
    #[tool(
        description = "Check a Markdown document (syntax, math, references, citations, layout) without writing files",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn validate_document(&self, Parameters(args): Parameters<DocumentArgs>) -> CallToolResult {
        reply(
            self.request(args)
                .and_then(|r| masu::compile(&r))
                .map(|out| json!({ "ok": true, "pages": out.pages, "diagnostics": out.warnings })),
        )
    }

    #[tool(
        description = "Compile Markdown to PDF and write a build manifest beside it",
        annotations(destructive_hint = true, open_world_hint = false)
    )]
    fn build_document(&self, Parameters(args): Parameters<BuildArgs>) -> CallToolResult {
        reply((|| {
            let output = args.output.as_deref().map(|o| self.path(o)).transpose()?;
            if args.document.markdown.is_some() && output.is_none() {
                return Err(Error::usage("missing-output", "`output` is required with `markdown`"));
            }
            let request = self.request(args.document)?;
            let report = masu::build(&request, &BuildOptions { output, manifest: None })?;
            Ok(json!({ "ok": true, "report": value(report) }))
        })())
    }

    #[tool(
        description = "List the built-in themes",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn list_themes(&self) -> CallToolResult {
        reply(Ok(json!({ "themes": masu::themes() })))
    }

    #[tool(
        description = "Check a PDF against its build manifest, optionally rebuilding it",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn verify_document(&self, Parameters(args): Parameters<VerifyArgs>) -> CallToolResult {
        reply((|| {
            let pdf = self.path(&args.pdf)?;
            let manifest = args.manifest.as_deref().map(|m| self.path(m)).transpose()?;
            let report = masu::verify(&pdf, manifest.as_deref(), args.rebuild, Some(&self.root))?;
            Ok(value(report))
        })())
    }

    #[tool(
        description = "Report the Masu version, renderer, platform and fonts",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn get_environment(&self) -> CallToolResult {
        reply(Ok(json!({ "root": ".", "environment": masu::environment() })))
    }
}

#[tool_handler]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::new(ServerCapabilities::builder().enable_tools().build());
        info.server_info = Implementation::new("masu", masu::VERSION);
        info.instructions = Some(
            "Compiles Markdown to reproducible PDF, offline. Paths are relative to the server root. \
             Never edit the author's text to silence a diagnostic without telling them."
                .into(),
        );
        info
    }
}

pub fn serve(root: &Path) -> Result<(), Error> {
    let fail = |e: String| Error::new(ErrorKind::Io, masu::Diagnostic::error("mcp", e));
    let root = std::fs::canonicalize(root).map_err(|e| fail(format!("{}: {e}", root.display())))?;
    // Relative paths in settings mean "relative to the root".
    std::env::set_current_dir(&root).map_err(|e| fail(e.to_string()))?;
    // A current-thread runtime keeps compilation on the main thread's full-size stack.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map_err(|e| fail(e.to_string()))?;
    runtime.block_on(async {
        let service = Server { root }.serve(stdio()).await.map_err(|e| fail(e.to_string()))?;
        service.waiting().await.map_err(|e| fail(e.to_string()))?;
        Ok(())
    })
}
