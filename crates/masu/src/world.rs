//! A Typst world backed only by memory: no filesystem, network or packages.

use std::collections::BTreeMap;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

pub struct MemoryWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    files: BTreeMap<String, Bytes>,
    main: FileId,
    today: Option<Datetime>,
}

fn id(path: &str) -> FileId {
    RootedPath::new(VirtualRoot::Project, VirtualPath::new(path).expect("internal path is valid")).intern()
}

impl MemoryWorld {
    pub fn new(files: BTreeMap<String, Bytes>, fonts: Vec<Font>, today: Option<Datetime>) -> Self {
        Self {
            library: LazyHash::new(Library::builder().build()),
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
            files,
            main: id("/main.typ"),
            today,
        }
    }
}

impl MemoryWorld {
    /// Changes one file, for another pass over the same document.
    pub fn set_file(&mut self, path: &str, data: Bytes) {
        self.files.insert(path.into(), data);
    }
}

impl World for MemoryWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.main
    }
    fn source(&self, file: FileId) -> FileResult<Source> {
        let bytes = self.file(file)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| FileError::InvalidUtf8)?;
        Ok(Source::new(file, text.to_string()))
    }
    fn file(&self, file: FileId) -> FileResult<Bytes> {
        if !matches!(file.root(), VirtualRoot::Project) {
            return Err(FileError::Other(Some("Typst packages are disabled".into())));
        }
        let path = file.vpath().get_with_slash();
        self.files.get(path).cloned().ok_or_else(|| FileError::NotFound(path.into()))
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        self.today
    }
}
