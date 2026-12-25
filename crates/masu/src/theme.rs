//! Built-in and project themes.
//!
//! A theme is a directory with `theme.typ`, exporting `theme(body)`, and an
//! optional `theme.toml` of default settings.

use crate::config::Settings;
use crate::diag::{Diagnostic, Error, Result};
use crate::sandbox;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

pub const COMMON: &str = include_str!("../themes/common.typ");

macro_rules! builtin {
    ($name:literal, $description:literal) => {
        (
            $name,
            $description,
            include_str!(concat!("../themes/", $name, "/theme.typ")),
            include_str!(concat!("../themes/", $name, "/theme.toml")),
        )
    };
}

const BUILTIN: [(&str, &str, &str, &str); 4] = [
    builtin!("academic", "Serif paper with numbered sections and equations"),
    builtin!("report", "Technical report with contents and left-aligned title"),
    builtin!("minimal", "Quiet sans-serif layout without numbering"),
    builtin!("specification", "Numbered specification with contents and running header"),
];

#[derive(Debug, Clone, Serialize)]
pub struct ThemeInfo {
    pub name: String,
    pub description: String,
}

pub fn list() -> Vec<ThemeInfo> {
    BUILTIN.iter().map(|t| ThemeInfo { name: t.0.into(), description: t.1.into() }).collect()
}

pub struct Theme {
    pub name: String,
    pub files: BTreeMap<String, Vec<u8>>,
    pub defaults: Settings,
    /// `[two_columns]` of `theme.toml`: defaults that apply to narrow columns.
    pub two_columns: Settings,
    /// `[three_columns]`, for three columns; without it, `[two_columns]` applies.
    pub three_columns: Option<Settings>,
}

impl Theme {
    pub fn sha256(&self) -> String {
        let mut listing = format!("common.typ {}\n", crate::sha256(COMMON.as_bytes()));
        for (name, data) in &self.files {
            listing.push_str(&format!("{name} {}\n", crate::sha256(data)));
        }
        crate::sha256(listing.as_bytes())
    }
}

/// The settings of a `theme.toml`, and those of its tables for columns.
type Defaults = (Settings, Settings, Option<Settings>);

fn defaults(text: &str, file: &str, warnings: &mut Vec<Diagnostic>) -> Result<Defaults> {
    let mut table: toml::Table = toml::from_str(text)
        .map_err(|e| Error::usage("invalid-theme", format!("{file}: {}", e.message())))?;
    let mut columns = |name: &str, warnings: &mut Vec<Diagnostic>| match table.remove(name) {
        Some(toml::Value::Table(t)) => settings(t, file, warnings).map(Some),
        Some(_) => Err(Error::usage("invalid-theme", format!("{file}: `{name}` is a table"))),
        None => Ok(None),
    };
    let two = columns("two_columns", warnings)?.unwrap_or_default();
    let three = columns("three_columns", warnings)?;
    Ok((settings(table, file, warnings)?, two, three))
}

fn settings(table: toml::Table, file: &str, warnings: &mut Vec<Diagnostic>) -> Result<Settings> {
    let mut unknown = Vec::new();
    let value = serde_json::to_value(table).map_err(|e| Error::usage("invalid-theme", e.to_string()))?;
    let settings = serde_ignored::deserialize(value, |p| unknown.push(p.to_string()))
        .map_err(|e: serde_json::Error| Error::usage("invalid-theme", format!("{file}: {e}")))?;
    for key in unknown {
        warnings
            .push(Diagnostic::warning("unknown-field", format!("unknown theme field `{key}`")).at(file, 0));
    }
    Ok(settings)
}

/// `name` is a built-in name or the absolute path of a theme directory.
pub fn load(name: &str, root: &Path, warnings: &mut Vec<Diagnostic>) -> Result<Theme> {
    if let Some((n, _, typ, toml)) = BUILTIN.iter().find(|t| t.0 == name) {
        let (defaults, two_columns, three_columns) = defaults(toml, "theme.toml", warnings)?;
        return Ok(Theme {
            name: n.to_string(),
            files: BTreeMap::from([("theme.typ".into(), typ.as_bytes().to_vec())]),
            defaults,
            two_columns,
            three_columns,
        });
    }
    let unknown = || {
        let names: Vec<&str> = BUILTIN.iter().map(|t| t.0).collect();
        Error::usage(
            "unknown-theme",
            format!(
                "unknown theme `{name}`: use one of {} or a directory containing theme.typ",
                names.join(", ")
            ),
        )
    };
    let dir = std::fs::canonicalize(name).map_err(|_| unknown())?;
    if !dir.starts_with(root) {
        return Err(Error::document("path-denied", "theme directory is outside the project root"));
    }
    let mut files = BTreeMap::new();
    let mut total = 0;
    let entries = std::fs::read_dir(&dir).map_err(|_| unknown())?;
    for entry in entries {
        let path = entry.map_err(|e| Error::io(e.to_string()))?.path();
        if path.is_dir() {
            continue;
        }
        let real = sandbox::canonical(&path)?;
        if !real.starts_with(root) {
            return Err(Error::document("path-denied", "theme file is outside the project root"));
        }
        let data = sandbox::read_limited(&real, 4 * 1024 * 1024)?;
        total += data.len();
        if total > 16 * 1024 * 1024 || files.len() >= 64 {
            return Err(Error::document("resource-limit", "theme directory is too large"));
        }
        files.insert(path.file_name().unwrap_or_default().to_string_lossy().into_owned(), data);
    }
    if !files.contains_key("theme.typ") {
        return Err(unknown());
    }
    let (defaults, two_columns, three_columns) = match files.get("theme.toml") {
        Some(d) => defaults(&String::from_utf8_lossy(d), "theme.toml", warnings)?,
        None => Default::default(),
    };
    let name = sandbox::relative(root, &dir);
    Ok(Theme { name, files, defaults, two_columns, three_columns })
}
