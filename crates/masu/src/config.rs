//! `masu.toml`, front matter and caller overrides.
//!
//! Precedence, highest first: caller (CLI/API) → front matter →
//! `masu.toml` → theme defaults → built-in defaults.

use crate::diag::{Diagnostic, Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CONFIG_FILE: &str = "masu.toml";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "one_or_many")]
    pub affiliation: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orcid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum V {
        One(String),
        Many(Vec<String>),
    }
    Ok(match V::deserialize(d)? {
        V::One(s) => vec![s],
        V::Many(v) => v,
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum AuthorInput {
    Name(String),
    Full(Author),
}

fn authors<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Option<Vec<Author>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum V {
        One(String),
        Many(Vec<AuthorInput>),
    }
    let full = |a| match a {
        AuthorInput::Name(name) => Author { name, ..Author::default() },
        AuthorInput::Full(a) => a,
    };
    Ok(Some(match V::deserialize(d)? {
        V::One(name) => vec![full(AuthorInput::Name(name))],
        V::Many(v) => v.into_iter().map(full).collect(),
    }))
}

/// Every setting that can come from any layer. `None` means "not set here".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    // Document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(
        default,
        alias = "author",
        deserialize_with = "authors",
        skip_serializing_if = "Option::is_none"
    )]
    pub authors: Option<Vec<Author>>,
    #[serde(rename = "abstract", skip_serializing_if = "Option::is_none")]
    pub abstract_: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    /// `YYYY-MM-DD`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    // Layout
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landscape: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u8>,
    /// Even out the columns of the last page (default on).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_columns: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cjk_font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mono_font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_spacing: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub justify: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toc: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toc_depth: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_headings: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_equations: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_numbers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// Rules around the title: `none`, `ruled`, `top` or `bottom`. Left out, the
    /// theme decides; the built-in themes draw none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_style: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,

    // Bibliography
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bibliography: Option<String>,
    /// A built-in CSL style name or a path to a `.csl` file.
    #[serde(alias = "csl", skip_serializing_if = "Option::is_none")]
    pub citation_style: Option<String>,
}

impl Settings {
    /// Overlay `upper` on top of `self`.
    pub fn overlay(&mut self, upper: &Settings) {
        let mut base = serde_json::to_value(&*self).expect("settings serialize");
        let top = serde_json::to_value(upper).expect("settings serialize");
        if let (Some(base), Some(top)) = (base.as_object_mut(), top.as_object()) {
            base.extend(top.clone());
        }
        *self = serde_json::from_value(base).expect("settings round-trip");
    }
}

#[derive(Debug, Default, Deserialize)]
struct DocumentTable {
    source: Option<String>,
    output: Option<String>,
    #[serde(flatten)]
    rest: BTreeMap<String, toml::Value>,
}

#[derive(Debug, Default, Deserialize)]
struct BibliographyTable {
    source: Option<String>,
    style: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct BuildTable {
    manifest: Option<bool>,
    reproducible: Option<bool>,
    offline: Option<bool>,
    font_dirs: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
struct ConfigFile {
    #[serde(default)]
    document: DocumentTable,
    #[serde(default)]
    layout: BTreeMap<String, toml::Value>,
    #[serde(default)]
    bibliography: BibliographyTable,
    #[serde(default)]
    build: BuildTable,
}

/// A parsed `masu.toml`.
#[derive(Debug, Default)]
pub struct ProjectConfig {
    pub source: Option<String>,
    pub output: Option<String>,
    pub manifest: Option<bool>,
    pub font_dirs: Vec<String>,
    pub settings: Settings,
}

const DOCUMENT_KEYS: &[&str] =
    &["title", "subtitle", "authors", "author", "abstract", "keywords", "date", "doi", "language"];

/// Deserialize a flat settings table, warning about keys nobody reads.
fn flat_settings(
    table: serde_json::Map<String, serde_json::Value>,
    file: &str,
    context: &str,
    allowed: Option<&[&str]>,
    warnings: &mut Vec<Diagnostic>,
) -> Result<Settings> {
    let mut unknown = Vec::new();
    let mut table = table;
    if let Some(allowed) = allowed {
        table.retain(|k, _| {
            let ok = allowed.contains(&k.as_str());
            if !ok {
                unknown.push(k.clone());
            }
            ok
        });
    }
    let settings: Settings =
        serde_ignored::deserialize(serde_json::Value::Object(table), |path| unknown.push(path.to_string()))
            .map_err(|e| {
            Error::new(
                ErrorKind::Usage,
                Diagnostic::error("invalid-config", format!("{context}: {e}")).at(file, 0),
            )
        })?;
    for key in unknown {
        warnings.push(
            Diagnostic::warning("unknown-field", format!("unknown field `{key}` in {context}")).at(file, 0),
        );
    }
    Ok(settings)
}

fn to_json(map: BTreeMap<String, toml::Value>) -> serde_json::Map<String, serde_json::Value> {
    map.into_iter()
        .map(|(k, v)| {
            // TOML dates are a distinct type; settings expect strings.
            let v = match v {
                toml::Value::Datetime(d) => serde_json::Value::String(d.to_string()),
                other => serde_json::to_value(other).unwrap_or_default(),
            };
            (k, v)
        })
        .collect()
}

pub fn parse_config(text: &str, file: &str, warnings: &mut Vec<Diagnostic>) -> Result<ProjectConfig> {
    let mut unknown = Vec::new();
    let invalid = |e: toml::de::Error| {
        let line = e.span().map_or(0, |s| text[..s.start.min(text.len())].matches('\n').count() + 1);
        Error::new(
            ErrorKind::Usage,
            Diagnostic::error("invalid-config", e.message().to_string()).at(file, line),
        )
    };
    let de = toml::Deserializer::parse(text).map_err(invalid)?;
    let raw: ConfigFile = serde_ignored::deserialize(de, |p| unknown.push(p.to_string())).map_err(invalid)?;
    for key in unknown {
        warnings.push(Diagnostic::warning("unknown-field", format!("unknown field `{key}`")).at(file, 0));
    }

    let mut settings =
        flat_settings(to_json(raw.document.rest), file, "[document]", Some(DOCUMENT_KEYS), warnings)?;
    let layout = flat_settings(to_json(raw.layout), file, "[layout]", None, warnings)?;
    settings.overlay(&layout);
    if raw.bibliography.source.is_some() {
        settings.bibliography = raw.bibliography.source;
    }
    if raw.bibliography.style.is_some() {
        settings.citation_style = raw.bibliography.style;
    }
    if raw.build.offline == Some(false) {
        warnings.push(
            Diagnostic::warning(
                "unsupported-option",
                "`offline = false` is ignored: Masu never accesses the network",
            )
            .at(file, 0),
        );
    }
    if raw.build.reproducible == Some(false) {
        warnings.push(
            Diagnostic::warning(
                "unsupported-option",
                "`reproducible = false` is ignored: builds are always reproducible",
            )
            .at(file, 0),
        );
    }
    Ok(ProjectConfig {
        source: raw.document.source,
        output: raw.document.output,
        manifest: raw.build.manifest,
        font_dirs: raw.build.font_dirs.unwrap_or_default(),
        settings,
    })
}

/// Split `---` YAML front matter off a Markdown source and parse it.
pub fn front_matter(text: &str, file: &str, warnings: &mut Vec<Diagnostic>) -> Result<Settings> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return Ok(Settings::default());
    }
    let mut yaml = String::new();
    let mut closed = false;
    for line in lines {
        if line.trim_end() == "---" {
            closed = true;
            break;
        }
        yaml.push_str(line);
        yaml.push('\n');
    }
    if !closed || yaml.trim().is_empty() {
        return Ok(Settings::default());
    }
    // A YAML value refuses a key that is written twice; a JSON one would keep
    // the last and drop the first without a word.
    let value: serde_json::Value = serde_norway::from_str::<serde_norway::Value>(&yaml)
        .and_then(|_| serde_norway::from_str(&yaml))
        .map_err(|e| {
            let line = e.location().map_or(0, |l| l.line() + 1);
            Error::new(
                ErrorKind::Usage,
                Diagnostic::error("invalid-front-matter", e.to_string()).at(file, line),
            )
        })?;
    let serde_json::Value::Object(map) = value else {
        return Err(Error::new(
            ErrorKind::Usage,
            Diagnostic::error("invalid-front-matter", "front matter must be a mapping").at(file, 2),
        ));
    };
    flat_settings(map, file, "front matter", None, warnings)
}
