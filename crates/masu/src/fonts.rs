//! Fonts come from the binary or from directories inside the project. System
//! fonts are never used, so output does not depend on the machine.

use crate::diag::{Error, Result};
use crate::sandbox;
use std::path::Path;
use std::sync::OnceLock;
use typst::foundations::Bytes;
use typst::text::Font;

#[cfg(feature = "bundled-fonts")]
macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/fonts/", $name)).as_slice()
    };
}

#[cfg(feature = "bundled-fonts")]
fn extra() -> Vec<&'static [u8]> {
    vec![
        asset!("NotoSerifJP-Regular.otf"),
        asset!("NotoSerifJP-Bold.otf"),
        asset!("NotoSansJP-Regular.otf"),
        asset!("NotoSansJP-Bold.otf"),
        asset!("SourceSans3-Regular.otf"),
        asset!("SourceSans3-Bold.otf"),
        asset!("SourceSans3-It.otf"),
        asset!("SourceSans3-BoldIt.otf"),
    ]
}

#[cfg(not(feature = "bundled-fonts"))]
fn extra() -> Vec<&'static [u8]> {
    Vec::new()
}

#[derive(Clone)]
pub struct FontFile {
    pub sha256: String,
    /// `bundled` or a project-relative path.
    pub origin: String,
    pub fonts: Vec<Font>,
}

impl FontFile {
    fn new(data: Bytes, origin: String) -> Self {
        Self { sha256: crate::sha256(&data), fonts: Font::iter(data.clone()).collect(), origin }
    }
    pub fn family(&self) -> String {
        self.fonts.first().map(|f| f.info().family.to_string()).unwrap_or_default()
    }
}

fn bundled() -> &'static [FontFile] {
    static FONTS: OnceLock<Vec<FontFile>> = OnceLock::new();
    FONTS.get_or_init(|| {
        typst_assets::fonts()
            .chain(extra())
            .map(|data| FontFile::new(Bytes::new(data), "bundled".into()))
            .collect()
    })
}

/// Bundled fonts followed by those in `dirs`, in a deterministic order.
pub fn load(root: &Path, dirs: &[std::path::PathBuf]) -> Result<Vec<FontFile>> {
    let mut all = bundled().to_vec();
    let mut total = 0;
    for dir in dirs {
        let entries = std::fs::read_dir(dir)
            .map_err(|e| Error::io(format!("cannot read font directory {}: {e}", dir.display())))?;
        let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
        paths.sort();
        for path in paths {
            let is_font = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| ["ttf", "otf", "ttc", "otc"].contains(&e.to_ascii_lowercase().as_str()));
            if !is_font {
                continue;
            }
            let real = sandbox::canonical(&path)?;
            if !real.starts_with(root) {
                return Err(Error::document(
                    "path-denied",
                    format!("font {} is outside the project root", path.display()),
                ));
            }
            let data = sandbox::read_limited(&real, 64 * 1024 * 1024)?;
            total += data.len();
            if total > 256 * 1024 * 1024 {
                return Err(Error::document("resource-limit", "project fonts exceed 256 MiB"));
            }
            let file = FontFile::new(Bytes::new(data), sandbox::relative(root, &real));
            if file.fonts.is_empty() {
                return Err(Error::document(
                    "invalid-font",
                    format!("{} is not a usable font", path.display()),
                ));
            }
            all.push(file);
        }
    }
    Ok(all)
}
