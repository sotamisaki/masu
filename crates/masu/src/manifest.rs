//! Build manifest: everything needed to check or repeat a build.
//!
//! It contains no timestamps, user names or absolute paths.

use crate::config::Settings;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Renderer {
    pub typst: String,
    pub comrak: String,
    pub hayagriva: String,
    /// Empty in manifests written before diagrams were drawn.
    #[serde(default)]
    pub merman: String,
}

impl Renderer {
    /// Must match the exact pins in Cargo.toml (checked by a test).
    pub fn current() -> Self {
        Self {
            typst: "0.15.1".into(),
            comrak: "1.4.0".into(),
            hayagriva: "0.10.1".into(),
            merman: "0.13.1".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Platform {
    pub os: String,
    pub arch: String,
    pub target: String,
    pub profile: String,
}

impl Platform {
    pub fn current() -> Self {
        Self {
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            target: env!("MASU_TARGET").into(),
            profile: if cfg!(debug_assertions) { "debug" } else { "release" }.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHash {
    pub path: String,
    pub sha256: String,
}

impl FileHash {
    pub fn new(path: String, data: &[u8]) -> Self {
        Self { path, sha256: crate::sha256(data) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontHash {
    pub family: String,
    pub origin: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeHash {
    pub name: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputHash {
    /// Relative to the manifest's directory.
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
    pub pages: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildInfo {
    pub source: Option<String>,
    pub config: Option<String>,
    pub font_dirs: Vec<PathBuf>,
    /// Caller overrides, replayed by `verify --rebuild`.
    pub overrides: Settings,
    /// Effective settings after all layers, for information.
    pub settings: Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reproducibility {
    pub source_date_epoch: Option<i64>,
    pub system_fonts: bool,
    pub network_access: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: u32,
    pub masu_version: String,
    pub renderer: Renderer,
    pub platform: Platform,
    pub build: BuildInfo,
    /// Project root relative to the manifest's directory.
    pub root: String,
    pub sources: Vec<FileHash>,
    pub assets: Vec<FileHash>,
    pub fonts: Vec<FontHash>,
    pub theme: ThemeHash,
    /// Hash of the generated typesetting input (content level).
    pub content_sha256: String,
    pub output: OutputHash,
    pub reproducibility: Reproducibility,
}

impl Manifest {
    pub fn to_json(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("manifest serializes");
        s.push('\n');
        s
    }
}
