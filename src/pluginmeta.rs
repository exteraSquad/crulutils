use crate::cursor::{Cursor, DecodeError};
use crate::section::NO_OFFSET;

pub struct PluginMetaEntry { pub key: String, pub value: String, }

pub struct PluginMeta {
    pub title: String,
    pub id: String,
    pub version: String,
    pub version_num: u32,
    pub author: String,
    pub app_version: String,
    pub sdk_version: String,
    pub is_release: bool,
    pub extra: Vec<PluginMetaEntry>,
    pub build_hash: String,
    pub desc_offset: u64,
    pub icon_offset: Option<u64>,
}

pub fn parse(payload: &[u8]) -> Result<PluginMeta, DecodeError> {
    let mut cur = Cursor::new(payload);

    let title = cur.read_string("title")?.to_string();
    let id = cur.read_string("id")?.to_string();
    let version = cur.read_string("version")?.to_string();
    let version_num = cur.read_u32("version_num")?;
    let author = cur.read_string("author")?.to_string();
    let app_version = cur.read_string("app_version")?.to_string();
    let sdk_version = cur.read_string("sdk_version")?.to_string();
    let is_release = cur.read_u8("is_release")? != 0;

    let extra_count = cur.read_u32("extra_count")?;
    let mut extra = Vec::with_capacity(extra_count as usize);
    for _ in 0..extra_count {
        let key = cur.read_string("extra.key")?.to_string();
        let value = cur.read_string("extra.value")?.to_string();
        extra.push(PluginMetaEntry { key, value });
    }

    let build_hash = cur.read_string("build_hash")?.to_string();
    let desc_offset = cur.read_u64("desc_offset")?;
    let icon_offset = cur.read_u64("icon_offset")?;

    Ok(PluginMeta {
        title,
        id,
        version,
        version_num,
        author,
        app_version,
        sdk_version,
        is_release,
        extra,
        build_hash,
        desc_offset,
        icon_offset: if icon_offset == NO_OFFSET { None } else { Some(icon_offset) },
    })
}
