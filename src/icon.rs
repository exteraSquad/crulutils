use crate::cursor::{Cursor, DecodeError};

pub struct Icon<'a> { pub file_name: String, pub data: &'a [u8], }

pub fn parse(payload: &[u8]) -> Result<Icon<'_>, DecodeError> {
    let mut cur = Cursor::new(payload);

    let file_name = cur.read_string("file_name")?.to_string();
    let data = cur.read_bytes("data")?;

    Ok(Icon { file_name, data })
}
