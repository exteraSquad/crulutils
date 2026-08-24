use crate::cursor::{Cursor, DecodeError};

pub struct RefMapEntry { pub key: String, pub path: String, }

pub fn parse(payload: &[u8]) -> Result<Vec<RefMapEntry>, DecodeError> {
    let mut cur = Cursor::new(payload);

    let count = cur.read_u32("count")?;
    let mut entries = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let key = cur.read_string("key")?.to_string();
        let path = cur.read_string("path")?.to_string();
        entries.push(RefMapEntry { key, path });
    }

    Ok(entries)
}
