use crate::cursor::{Cursor, DecodeError};

pub struct DescriptionEntry { pub locale: String, pub text: String, }

pub fn parse(payload: &[u8]) -> Result<Vec<DescriptionEntry>, DecodeError> {
    let mut cur = Cursor::new(payload);

    let count = cur.read_u32("count")?;
    let mut entries = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let locale = cur.read_string("locale")?.to_string();
        let text = cur.read_string("text")?.to_string();
        entries.push(DescriptionEntry { locale, text });
    }

    Ok(entries)
}
