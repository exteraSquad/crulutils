use crate::cursor::{Cursor, DecodeError};

pub struct FsEntry {
    pub relative_path: String,
    pub is_dir: bool,
    pub size: u64,
    pub hash: u64,
    pub fs_offset: u64,
}

pub fn parse(payload: &[u8]) -> Result<Vec<FsEntry>, DecodeError> {
    let mut cur = Cursor::new(payload);

    let count = cur.read_u32("count")?;
    let mut entries = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let relative_path = cur.read_string("relative_path")?.to_string();
        let is_dir = cur.read_u8("is_dir")? != 0;
        let size = cur.read_u64("size")?;
        let hash = cur.read_u64("hash")?;
        let fs_offset = cur.read_u64("fs_offset")?;
        entries.push(FsEntry { relative_path, is_dir, size, hash, fs_offset });
    }

    Ok(entries)
}

pub fn file_bytes<'a>(fs_payload: &'a [u8], entry: &FsEntry) -> Option<&'a [u8]> {
    if entry.is_dir { return None; }
    let start = entry.fs_offset as usize;
    let end = start.checked_add(entry.size as usize)?;
    fs_payload.get(start..end)
}
