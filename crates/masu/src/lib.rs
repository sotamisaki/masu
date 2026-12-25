//! Masu: a portable, reproducible document compiler.
//!
//! ```no_run
//! let request = masu::Request { source: Some("paper.md".into()), ..Default::default() };
//! let output = masu::compile(&request)?;
//! std::fs::write("paper.pdf", &output.pdf).unwrap();
//! # Ok::<(), masu::Error>(())
//! ```

mod compile;
pub mod config;
mod diag;
mod diagram;
mod emit;
mod files;
mod fonts;
mod ir;
mod manifest;
mod math;
mod parse;
mod sandbox;
mod theme;
mod world;

pub use compile::{Output, Request, compile};
pub use config::{Author, Settings};
pub use diag::{Diagnostic, Error, ErrorKind, Result, Severity};
pub use files::{BuildOptions, BuildReport, Check, VerifyReport, build, manifest_path, verify};
pub use manifest::{Manifest, Platform, Renderer};
pub use theme::{ThemeInfo, list as themes};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) fn sha256(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Version and environment facts, as reported by `doctor`.
#[derive(Debug, serde::Serialize)]
pub struct Environment {
    pub masu_version: &'static str,
    pub renderer: Renderer,
    pub platform: Platform,
    pub font_families: Vec<String>,
    pub themes: Vec<ThemeInfo>,
}

pub fn environment() -> Environment {
    let families: std::collections::BTreeSet<String> = fonts::load(std::path::Path::new("."), &[])
        .map(|f| f.iter().map(|f| f.family()).collect())
        .unwrap_or_default();
    Environment {
        masu_version: VERSION,
        renderer: Renderer::current(),
        platform: Platform::current(),
        font_families: families.into_iter().collect(),
        themes: themes(),
    }
}
