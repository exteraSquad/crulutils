#[derive(Debug)]
pub struct DecodeError { pub field: &'static str, }

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to decode field '{}': unexpected end of payload", self.field)
    }
}

impl std::error::Error for DecodeError {}

pub struct Cursor<'a> { data: &'a [u8], pos: usize, }

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn take(&mut self, field: &'static str, len: usize) -> Result<&'a [u8], DecodeError> {
        if self.data.len() - self.pos < len { return Err(DecodeError { field }); }
        let slice = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }

    pub fn read_u8(&mut self, field: &'static str) -> Result<u8, DecodeError> { Ok(self.take(field, 1)?[0]) }

    pub fn read_u32(&mut self, field: &'static str) -> Result<u32, DecodeError> {
        let bytes = self.take(field, 4)?;
        Ok(u32::from_le_bytes(bytes.try_into().expect("length checked above")))
    }

    pub fn read_u64(&mut self, field: &'static str) -> Result<u64, DecodeError> {
        let bytes = self.take(field, 8)?;
        Ok(u64::from_le_bytes(bytes.try_into().expect("length checked above")))
    }

    pub fn read_bytes(&mut self, field: &'static str) -> Result<&'a [u8], DecodeError> {
        let len = self.read_u32(field)? as usize;
        self.take(field, len)
    }

    pub fn read_string(&mut self, field: &'static str) -> Result<&'a str, DecodeError> {
        let bytes = self.read_bytes(field)?;
        std::str::from_utf8(bytes).map_err(|_| DecodeError { field })
    }

    #[allow(dead_code)]
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }
}
