use std::path::Path;

use crate::description::DescriptionEntry;
use crate::document::{self, Document, OpenError};
use crate::fs::FsEntry;
use crate::icon::Icon;
use crate::pluginmeta::PluginMeta;
use crate::pypi::PypiSection;
use crate::refmap::RefMapEntry;
use crate::zstdfs::ZstdFsSection;

#[derive(Debug)]
pub enum PluginError {
    Open(OpenError),
    Decode(crate::cursor::DecodeError),
}

impl std::fmt::Display for PluginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open(err) => write!(f, "{err}"),
            Self::Decode(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for PluginError {}

impl From<OpenError> for PluginError {
    fn from(err: OpenError) -> Self {
        Self::Open(err)
    }
}

impl From<crate::cursor::DecodeError> for PluginError {
    fn from(err: crate::cursor::DecodeError) -> Self {
        Self::Decode(err)
    }
}

pub struct Plugin {
    doc: Document,
    pub meta: PluginMeta,
    pub description: Vec<DescriptionEntry>,
    pub refmap: Vec<RefMapEntry>,
    pub fs_entries: Vec<FsEntry>,
    pub zstdfs: ZstdFsSection,
    pub pypi: Option<PypiSection>,
}

pub fn open(path: &Path) -> Result<Plugin, PluginError> {
    let doc = document::open(path)?;
    from_document(doc)
}

pub fn open_bytes(data: Vec<u8>) -> Result<Plugin, PluginError> {
    let doc = document::from_bytes(data)?;
    from_document(doc)
}

fn from_document(doc: Document) -> Result<Plugin, PluginError> {
    let meta = crate::pluginmeta::parse(doc.pluginmeta_payload())?;
    let description = crate::description::parse(doc.description_payload())?;
    let refmap = crate::refmap::parse(doc.refmap_payload())?;
    let fs_entries = crate::fs::parse(doc.fsmeta_payload())?;
    let zstdfs = crate::zstdfs::parse(doc.zstdfsmeta_payload())?;
    let pypi = match doc.pypimeta_payload() {
        Some(payload) => Some(crate::pypi::parse(payload)?),
        None => None,
    };

    Ok(Plugin { doc, meta, description, refmap, fs_entries, zstdfs, pypi })
}

impl Plugin {
    pub fn icon(&self) -> Option<Result<Icon<'_>, crate::cursor::DecodeError>> {
        self.doc.icon_payload().map(crate::icon::parse)
    }

    pub fn description_text(&self, locale: &str) -> Option<&str> {
        self.description
            .iter()
            .find(|entry| entry.locale == locale)
            .map(|entry| entry.text.as_str())
    }

    pub fn refmap_path(&self, key: &str) -> Option<&str> {
        self.refmap.iter().find(|entry| entry.key == key).map(|entry| entry.path.as_str())
    }

    pub fn find_fs_entry(&self, relative_path: &str) -> Option<&FsEntry> {
        self.fs_entries.iter().find(|entry| entry.relative_path == relative_path)
    }

    pub fn fs_file_bytes(&self, entry: &FsEntry) -> Option<&[u8]> {
        crate::fs::file_bytes(self.doc.fs_payload(), entry)
    }

    pub fn find_zstdfs_entry(&self, relative_path: &str) -> Option<&crate::zstdfs::ZstdFsEntry> {
        self.zstdfs.entries.iter().find(|entry| entry.relative_path == relative_path)
    }

    pub fn zstdfs_file_bytes(&self, entry: &crate::zstdfs::ZstdFsEntry) -> Option<&[u8]> {
        crate::zstdfs::file_bytes(self.doc.zstdfs_payload(), entry)
    }

    pub fn zstdfs_file_decompressed(&self, entry: &crate::zstdfs::ZstdFsEntry)
        -> Option<Result<Vec<u8>, crate::zstdfs::DecompressError>> {
        self.zstdfs_file_bytes(entry).map(crate::zstdfs::decompress)
    }

    pub fn verify_hash(data: &[u8], expected: u64) -> bool {
        crate::bithash::hash(data, 0) == expected
    }

    pub fn find_wheel_entry(&self, name: &str) -> Option<&crate::pypi::WheelEntry> {
        self.pypi.as_ref()?.wheels.iter().find(|entry| entry.name == name)
    }

    pub fn wheel_bytes(&self, entry: &crate::pypi::WheelEntry) -> Option<&[u8]> {
        crate::pypi::wheel_bytes(self.doc.pypi_payload()?, entry)
    }
}
