pub const MAGIC: &[u8; 4] = b"CRSC";
pub const FORMAT_VERSION: u8 = 1;
pub const HEADER_LEN: usize = 12;

pub const NO_OFFSET: u64 = u64::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionType {
    PluginMeta,
    Description,
    Icon,
    RefMap,
    FsMeta,
    Fs,
    ZstdFsMeta,
    ZstdFs,
    PypiMeta,
    Pypi,
    Opaque(u8),
}

impl SectionType {
    fn from_byte(byte: u8) -> Self {
        match byte {
            1 => Self::PluginMeta,
            2 => Self::Description,
            3 => Self::Icon,
            4 => Self::RefMap,
            5 => Self::FsMeta,
            6 => Self::Fs,
            7 => Self::ZstdFsMeta,
            8 => Self::ZstdFs,
            16 => Self::PypiMeta,
            17 => Self::Pypi,
            other => Self::Opaque(other),
        }
    }
}

pub struct Section<'a> {
    pub ty: SectionType,
    pub version: u8,
    pub payload: &'a [u8],
    pub payload_offset: usize,
}

#[derive(Debug)]
pub enum SectionError {
    TooShort { at: u64 },
    BadMagic { at: u64 },
    PayloadTruncated { at: u64, expected: usize, remaining: usize },
}

impl std::fmt::Display for SectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooShort { at } => write!(f, "section header truncated at offset {at}"),
            Self::BadMagic { at } => write!(f, "bad section magic at offset {at}"),
            Self::PayloadTruncated { at, expected, remaining } => write!(
                f,
                "section payload truncated at offset {at}: expected {expected} bytes, {remaining} remaining"
            ),
        }
    }
}

impl std::error::Error for SectionError {}

pub fn read_one(data: &[u8], file_offset: u64) -> Result<(Section<'_>, usize), SectionError> {
    if data.len() < HEADER_LEN {
        return Err(SectionError::TooShort { at: file_offset });
    }
    if &data[0..4] != MAGIC {
        return Err(SectionError::BadMagic { at: file_offset });
    }

    let section_ty = SectionType::from_byte(data[4]);
    let version = data[5];
    let payload_len = u32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;

    let remaining = data.len() - HEADER_LEN;
    if remaining < payload_len {
        return Err(SectionError::PayloadTruncated {
            at: file_offset,
            expected: payload_len,
            remaining,
        });
    }

    let payload = &data[HEADER_LEN..HEADER_LEN + payload_len];
    let section = Section { ty: section_ty, version, payload, payload_offset: HEADER_LEN };
    Ok((section, HEADER_LEN + payload_len))
}
