#![allow(dead_code)]
use masu::{Error, Output, Request, compile};
use std::path::Path;
use tempfile::TempDir;

/// A project directory containing `files`.
pub fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, content) in files {
        write(dir.path(), name, content.as_bytes());
    }
    dir
}

pub fn write(dir: &Path, name: &str, content: &[u8]) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

pub fn request(dir: &Path) -> Request {
    Request { source: Some(dir.join("paper.md")), ..Request::default() }
}

pub fn run(markdown: &str) -> Result<Output, Error> {
    let dir = project(&[("paper.md", markdown)]);
    compile(&request(dir.path()))
}

pub fn ok(markdown: &str) -> Output {
    run(markdown).unwrap_or_else(|e| panic!("expected success for {markdown:?}:\n{e}"))
}

/// Codes of the diagnostics of a failing compilation.
pub fn codes(result: Result<Output, Error>) -> Vec<String> {
    match result {
        Ok(_) => panic!("expected a failure"),
        Err(e) => e.diagnostics.into_iter().map(|d| d.code).collect(),
    }
}

pub fn fails(markdown: &str, code: &str) {
    let found = codes(run(markdown));
    assert!(found.iter().any(|c| c == code), "{markdown:?}: expected {code}, got {found:?}");
}

/// A 1x1 transparent PNG.
pub const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00,
    0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x50, 0x70, 0x68, 0xf8, 0x0f, 0x00, 0x03,
    0x44, 0x01, 0xe0, 0xed, 0xf4, 0xad, 0x94, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42,
    0x60, 0x82,
];
