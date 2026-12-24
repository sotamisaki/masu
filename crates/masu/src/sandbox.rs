//! All reads of document resources go through here.
//!
//! A resource must resolve, after following symlinks, to a regular file inside
//! the project root, and must not exceed its size limit.

use crate::diag::{Error, Result};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const MAX_SOURCE: u64 = 8 * 1024 * 1024;
pub const MAX_ASSET: u64 = 32 * 1024 * 1024;
pub const MAX_TOTAL_ASSETS: u64 = 256 * 1024 * 1024;
pub const MAX_PIXELS: usize = 100_000_000;

/// Read a whole file, refusing anything that is not a regular file within `limit`.
pub fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let fail = |e: std::io::Error| Error::io(format!("cannot read {}: {e}", path.display()));
    // Check the type before opening: opening a FIFO would block.
    let meta = std::fs::metadata(path).map_err(fail)?;
    if !meta.is_file() {
        return Err(Error::io(format!("{} is not a regular file", path.display())));
    }
    let mut data = Vec::new();
    std::fs::File::open(path).map_err(fail)?.take(limit + 1).read_to_end(&mut data).map_err(fail)?;
    if data.len() as u64 > limit {
        return Err(Error::document(
            "resource-limit",
            format!("{} is larger than the {} MiB limit", path.display(), limit / 1024 / 1024),
        ));
    }
    Ok(data)
}

pub fn canonical(path: &Path) -> Result<PathBuf> {
    std::fs::canonicalize(path).map_err(|e| Error::io(format!("cannot open {}: {e}", path.display())))
}

/// Resolve `reference` (written inside a document) against `base`, staying in `root`.
/// `root` must already be canonical.
pub fn resolve(root: &Path, base: &Path, reference: &str) -> Result<PathBuf> {
    let path = Path::new(reference);
    let denied = |why: &str| Error::document("path-denied", format!("`{reference}` {why}"));
    if path.components().any(|c| matches!(c, Component::Prefix(_) | Component::RootDir)) {
        return Err(denied("is an absolute path; use a path relative to the document"));
    }
    let full = base.join(path);
    let real = std::fs::canonicalize(&full)
        .map_err(|_| Error::document("missing-file", format!("`{reference}` does not exist")))?;
    if !real.starts_with(root) {
        return Err(denied("resolves outside the project root"));
    }
    Ok(real)
}

/// `path` relative to `root` with forward slashes, for manifests and messages.
pub fn relative(root: &Path, path: &Path) -> String {
    let mut up = Vec::new();
    let mut base = root;
    loop {
        if let Ok(rest) = path.strip_prefix(base) {
            let mut parts = up;
            parts.extend(rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()));
            return if parts.is_empty() { ".".into() } else { parts.join("/") };
        }
        match base.parent() {
            Some(parent) => {
                base = parent;
                up.push("..".to_string());
            }
            None => return path.to_string_lossy().replace('\\', "/"),
        }
    }
}
