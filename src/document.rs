use std::path::Path;

use crate::section::{self, SectionType};

#[derive(Debug)]
pub enum OpenError {
    Io(std::io::Error),
    Section(section::SectionError),
    DuplicateSection { name: &'static str },
    MissingSection { name: &'static str },
    UnsupportedVersion { name: &'static str, version: u8 },
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "{err}"),
            Self::Section(err) => write!(f, "{err}"),
            Self::DuplicateSection { name } => write!(f, "duplicate {name} section"),
            Self::MissingSection { name } => write!(f, "missing required {name} section"),
            Self::UnsupportedVersion { name, version } => {
                write!(f, "{name} section has unsupported format version {version}")
            }
        }
    }
}

impl std::error::Error for OpenError {}

pub struct Document {
    data: Vec<u8>,
    pluginmeta: (usize, usize),
    description: (usize, usize),
    refmap: (usize, usize),
    fsmeta: (usize, usize),
    fs: (usize, usize),
    zstdfsmeta: (usize, usize),
    zstdfs: (usize, usize),
    icon: Option<(usize, usize)>,
    pypimeta: Option<(usize, usize)>,
    pypi: Option<(usize, usize)>,
}

pub fn open(path: &Path) -> Result<Document, OpenError> {
    let data = std::fs::read(path).map_err(OpenError::Io)?;
    from_bytes(data)
}

pub fn from_bytes(data: Vec<u8>) -> Result<Document, OpenError> {
    let mut pluginmeta = None;
    let mut description = None;
    let mut refmap = None;
    let mut fsmeta = None;
    let mut fs = None;
    let mut zstdfsmeta = None;
    let mut zstdfs = None;
    let mut icon = None;
    let mut pypimeta = None;
    let mut pypi = None;

    let mut offset = 0usize;
    while offset < data.len() {
        let (parsed, consumed) = section::read_one(&data[offset..], offset as u64)
            .map_err(OpenError::Section)?;

        let slot = match parsed.ty {
            SectionType::PluginMeta => Some((&mut pluginmeta, "pluginmeta")),
            SectionType::Description => Some((&mut description, "description")),
            SectionType::RefMap => Some((&mut refmap, "refmap")),
            SectionType::FsMeta => Some((&mut fsmeta, "fsmeta")),
            SectionType::Fs => Some((&mut fs, "fs")),
            SectionType::ZstdFsMeta => Some((&mut zstdfsmeta, "zstdfsmeta")),
            SectionType::ZstdFs => Some((&mut zstdfs, "zstdfs")),
            SectionType::Icon => Some((&mut icon, "icon")),
            SectionType::PypiMeta => Some((&mut pypimeta, "pypimeta")),
            SectionType::Pypi => Some((&mut pypi, "pypi")),
            SectionType::Opaque(_) => None,
        };

        if let Some((slot, name)) = slot {
            if slot.is_some() { return Err(OpenError::DuplicateSection { name }); }
            if parsed.version != section::FORMAT_VERSION { return Err(OpenError::UnsupportedVersion { name, version: parsed.version }); }
            let payload_start = offset + parsed.payload_offset;
            let payload_end = payload_start + parsed.payload.len();
            *slot = Some((payload_start, payload_end));
        }

        offset += consumed;
    }

    let pluginmeta = pluginmeta.ok_or(OpenError::MissingSection { name: "pluginmeta" })?;
    let description = description.ok_or(OpenError::MissingSection { name: "description" })?;
    let refmap = refmap.ok_or(OpenError::MissingSection { name: "refmap" })?;
    let fsmeta = fsmeta.ok_or(OpenError::MissingSection { name: "fsmeta" })?;
    let fs = fs.ok_or(OpenError::MissingSection { name: "fs" })?;
    let zstdfsmeta = zstdfsmeta.ok_or(OpenError::MissingSection { name: "zstdfsmeta" })?;
    let zstdfs = zstdfs.ok_or(OpenError::MissingSection { name: "zstdfs" })?;

    Ok(Document { data, pluginmeta, description, refmap, fsmeta, fs, zstdfsmeta, zstdfs, icon, pypimeta, pypi })
}

impl Document {
    pub fn pluginmeta_payload(&self) -> &[u8] {
        &self.data[self.pluginmeta.0..self.pluginmeta.1]
    }

    pub fn description_payload(&self) -> &[u8] { &self.data[self.description.0..self.description.1] }

    pub fn refmap_payload(&self) -> &[u8] {
        &self.data[self.refmap.0..self.refmap.1]
    }

    pub fn fsmeta_payload(&self) -> &[u8] {
        &self.data[self.fsmeta.0..self.fsmeta.1]
    }

    pub fn fs_payload(&self) -> &[u8] {
        &self.data[self.fs.0..self.fs.1]
    }

    pub fn zstdfsmeta_payload(&self) -> &[u8] {
        &self.data[self.zstdfsmeta.0..self.zstdfsmeta.1]
    }

    pub fn zstdfs_payload(&self) -> &[u8] {
        &self.data[self.zstdfs.0..self.zstdfs.1]
    }

    pub fn icon_payload(&self) -> Option<&[u8]> {
        self.icon.map(|(start, end)| &self.data[start..end])
    }

    pub fn pypimeta_payload(&self) -> Option<&[u8]> {
        self.pypimeta.map(|(start, end)| &self.data[start..end])
    }

    pub fn pypi_payload(&self) -> Option<&[u8]> {
        self.pypi.map(|(start, end)| &self.data[start..end])
    }
}
