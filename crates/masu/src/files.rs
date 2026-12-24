//! Writing build results to disk and verifying them later.

use crate::compile::{Request, compile};
use crate::diag::{Diagnostic, Error, Result};
use crate::manifest::{Manifest, SCHEMA};
use crate::{VERSION, sandbox, sha256, theme};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Clone, Default)]
pub struct BuildOptions {
    pub output: Option<PathBuf>,
    /// `None` follows `[build] manifest`, which defaults to true.
    pub manifest: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct BuildReport {
    pub output: PathBuf,
    pub manifest: Option<PathBuf>,
    pub pages: usize,
    pub bytes: u64,
    pub sha256: String,
    pub warnings: Vec<Diagnostic>,
}

pub fn manifest_path(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_owned();
    name.push(".manifest.json");
    PathBuf::from(name)
}

/// Write through a new temporary file, so a symlink at `path` is replaced
/// rather than followed and readers never see a partial file.
fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    static SERIAL: AtomicU32 = AtomicU32::new(0);
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let tmp =
        dir.join(format!(".masu-{}-{}.tmp", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    let fail = |e: std::io::Error| Error::io(format!("cannot write {}: {e}", path.display()));
    let result = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .and_then(|mut f| std::io::Write::write_all(&mut f, data))
        .and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result.map_err(fail)
}

pub fn build(request: &Request, options: &BuildOptions) -> Result<BuildReport> {
    let mut result = compile(request)?;
    let output = options
        .output
        .clone()
        .or(result.configured_output.take())
        .or_else(|| result.source.as_ref().map(|s| s.with_extension("pdf")))
        .ok_or_else(|| Error::usage("missing-output", "an output path is required for in-memory input"))?;
    if !output.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
        return Err(Error::usage("invalid-output", "the output file name must end in .pdf"));
    }
    write_atomic(&output, &result.pdf)?;

    let manifest = if options.manifest.or(result.configured_manifest).unwrap_or(true) {
        let path = manifest_path(&output);
        let dir = sandbox::canonical(
            output.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")),
        )?;
        let mut manifest = result.manifest.clone();
        manifest.root = sandbox::relative(&dir, &result.root);
        manifest.output.path = output.file_name().unwrap_or_default().to_string_lossy().into_owned();
        write_atomic(&path, manifest.to_json().as_bytes())?;
        Some(path)
    } else {
        None
    };
    Ok(BuildReport {
        output,
        manifest,
        pages: result.pages,
        bytes: result.pdf.len() as u64,
        sha256: result.manifest.output.sha256,
        warnings: result.warnings,
    })
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub rebuilt: bool,
    pub checks: Vec<Check>,
}

impl VerifyReport {
    fn add(&mut self, name: impl Into<String>, ok: bool, detail: Option<String>) {
        self.ok &= ok;
        self.checks.push(Check { name: name.into(), ok, detail });
    }
}

/// Check a PDF against its manifest; with `rebuild`, also compile it again.
pub fn verify(
    pdf: &Path,
    manifest: Option<&Path>,
    rebuild: bool,
    root: Option<&Path>,
) -> Result<VerifyReport> {
    let manifest_file = manifest.map_or_else(|| manifest_path(pdf), Path::to_path_buf);
    let text = sandbox::read_limited(&manifest_file, 8 * 1024 * 1024)?;
    let manifest: Manifest = serde_json::from_slice(&text)
        .map_err(|e| Error::usage("invalid-manifest", format!("{}: {e}", manifest_file.display())))?;
    if manifest.schema != SCHEMA {
        return Err(Error::usage(
            "invalid-manifest",
            format!("unsupported manifest schema {}", manifest.schema),
        ));
    }
    let data = sandbox::read_limited(pdf, 1024 * 1024 * 1024)?;
    let mut report = VerifyReport { ok: true, rebuilt: false, checks: Vec::new() };
    let actual = sha256(&data);
    report.add(
        "output",
        actual == manifest.output.sha256,
        (actual != manifest.output.sha256)
            .then(|| format!("expected {}, got {actual}", manifest.output.sha256)),
    );

    let dir = manifest_file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let dir = sandbox::canonical(dir)?;
    let root = match root {
        Some(r) => sandbox::canonical(r)?,
        None => {
            let r = sandbox::canonical(&dir.join(&manifest.root))?;
            // On its own a manifest may only name a directory above or below itself.
            // An ancestor as wide as a home directory or a whole disk is not a project.
            let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
            let too_wide = r != dir
                && (r.parent().is_none()
                    || home.and_then(|h| std::fs::canonicalize(h).ok()).is_some_and(|h| h.starts_with(&r)));
            if too_wide || (!dir.starts_with(&r) && !r.starts_with(&dir)) {
                return Err(Error::usage(
                    "invalid-manifest",
                    "the manifest's project root is elsewhere or too broad; pass --root to confirm it",
                ));
            }
            r
        }
    };

    let mut inputs_present = true;
    for (kind, files) in [("source", &manifest.sources), ("asset", &manifest.assets)] {
        for file in files {
            if file.path == "<input>" {
                inputs_present = false;
                continue;
            }
            let name = format!("{kind}:{}", file.path);
            match sandbox::resolve(&root, &root, &file.path)
                .and_then(|p| sandbox::read_limited(&p, sandbox::MAX_ASSET))
            {
                Ok(mut bytes) => {
                    // Markdown is hashed after line-ending normalisation.
                    if Some(&file.path) == manifest.build.source.as_ref()
                        && let Ok(s) = std::str::from_utf8(&bytes)
                    {
                        bytes = s.trim_start_matches('\u{feff}').replace("\r\n", "\n").into_bytes();
                    }
                    let same = sha256(&bytes) == file.sha256;
                    report.add(name, same, (!same).then(|| "contents changed".into()));
                }
                Err(e) => {
                    inputs_present = false;
                    report.add(name, false, Some(e.diagnostics[0].message.clone()));
                }
            }
        }
    }
    let version_ok = manifest.masu_version == VERSION && manifest.renderer == crate::Renderer::current();
    report.add(
        "versions",
        version_ok,
        (!version_ok).then(|| format!("built with Masu {}", manifest.masu_version)),
    );
    let theme_name = if theme::list().iter().any(|t| t.name == manifest.theme.name) {
        manifest.theme.name.clone()
    } else {
        root.join(&manifest.theme.name).to_string_lossy().into_owned()
    };
    match theme::load(&theme_name, &root, &mut Vec::new()) {
        Ok(t) => report.add("theme", t.sha256() == manifest.theme.sha256, None),
        Err(e) => report.add("theme", false, Some(e.diagnostics[0].message.clone())),
    }

    if rebuild {
        if !inputs_present || manifest.build.source.is_none() {
            report.add("rebuild", false, Some("the sources needed to rebuild are not available".into()));
            return Ok(report);
        }
        let mut overrides = manifest.build.overrides.clone();
        // Replayed paths are root-relative.
        let join = |v: &mut String| *v = root.join(&*v).to_string_lossy().into_owned();
        if let Some(v) = &mut overrides.bibliography {
            join(v);
        }
        if let Some(v) = overrides.citation_style.as_mut().filter(|v| v.ends_with(".csl")) {
            join(v);
        }
        if let Some(v) = overrides.theme.as_mut().filter(|v| !theme::list().iter().any(|t| &t.name == *v)) {
            join(v);
        }
        let request = Request {
            source: manifest.build.source.as_ref().map(|s| root.join(s)),
            markdown: None,
            config: manifest.build.config.as_ref().map(|c| root.join(c)),
            root: Some(root.clone()),
            overrides,
            font_dirs: manifest.build.font_dirs.iter().map(|d| root.join(d)).collect(),
            source_date_epoch: manifest.reproducibility.source_date_epoch,
        };
        match compile(&request) {
            Ok(out) => {
                report.rebuilt = true;
                let same = out.manifest.output.sha256 == manifest.output.sha256;
                report.add(
                    "rebuild",
                    same,
                    (!same).then(|| {
                        let level = if out.manifest.content_sha256 != manifest.content_sha256 {
                            "content differs"
                        } else if out.pages != manifest.output.pages {
                            "same content, different page count"
                        } else {
                            "same content and page count, different bytes"
                        };
                        format!("{level}; got {}", out.manifest.output.sha256)
                    }),
                );
            }
            Err(e) => report.add("rebuild", false, Some(e.to_string())),
        }
    }
    Ok(report)
}
