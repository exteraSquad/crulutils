use crate::cursor::{Cursor, DecodeError};

pub struct ZstdFsEntry {
    pub relative_path: String,
    pub size: u64,
    pub hash: u64,
    pub fs_offset: u64,
}

pub struct ZstdFsSection {
    pub zstd_level: u8,
    pub entries: Vec<ZstdFsEntry>,
}

pub fn parse(payload: &[u8]) -> Result<ZstdFsSection, DecodeError> {
    let mut cur = Cursor::new(payload);

    let zstd_level = cur.read_u8("zstd_level")?;
    let count = cur.read_u32("count")?;
    let mut entries = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let relative_path = cur.read_string("relative_path")?.to_string();
        let size = cur.read_u64("size")?;
        let hash = cur.read_u64("hash")?;
        let fs_offset = cur.read_u64("fs_offset")?;
        entries.push(ZstdFsEntry { relative_path, size, hash, fs_offset });
    }

    Ok(ZstdFsSection { zstd_level, entries })
}

pub fn file_bytes<'a>(zstdfs_payload: &'a [u8], entry: &ZstdFsEntry) -> Option<&'a [u8]> {
    let start = entry.fs_offset as usize;
    let end = start.checked_add(entry.size as usize)?;
    zstdfs_payload.get(start..end)
}

#[derive(Debug)]
pub struct DecompressError(std::io::Error);

impl std::fmt::Display for DecompressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to decompress zstd data: {}", self.0)
    }
}

impl std::error::Error for DecompressError {}

pub fn decompress(compressed: &[u8]) -> Result<Vec<u8>, DecompressError> {
    zstd::stream::decode_all(compressed).map_err(DecompressError)
}
