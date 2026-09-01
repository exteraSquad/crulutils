use crate::cursor::{Cursor, DecodeError};

pub struct PypiEntry { pub name: String, pub version: String, pub metadata: String, }

pub struct PluginRefEntry { pub name: String, pub url: String, pub version: String, }

pub struct WheelEntry {
    pub name: String,
    pub file_name: String,
    pub dist_name: String,
    pub dist_version: String,
    pub size: u64,
    pub hash: u64,
    pub fs_offset: u64,
}

pub struct PypiSection {
    pub pypi: Vec<PypiEntry>,
    pub plugins: Vec<PluginRefEntry>,
    pub wheels: Vec<WheelEntry>,
}

pub fn parse(payload: &[u8]) -> Result<PypiSection, DecodeError> {
    let mut cur = Cursor::new(payload);

    let pypi_count = cur.read_u32("pypi_count")?;
    let mut pypi = Vec::with_capacity(pypi_count as usize);
    for _ in 0..pypi_count {
        let name = cur.read_string("pypi.name")?.to_string();
        let version = cur.read_string("pypi.version")?.to_string();
        let metadata = cur.read_string("pypi.metadata")?.to_string();
        pypi.push(PypiEntry { name, version, metadata });
    }

    let plugins_count = cur.read_u32("plugins_count")?;
    let mut plugins = Vec::with_capacity(plugins_count as usize);
    for _ in 0..plugins_count {
        let name = cur.read_string("plugins.name")?.to_string();
        let url = cur.read_string("plugins.url")?.to_string();
        let version = cur.read_string("plugins.version")?.to_string();
        plugins.push(PluginRefEntry { name, url, version });
    }

    let wheels_count = cur.read_u32("wheels_count")?;
    let mut wheels = Vec::with_capacity(wheels_count as usize);
    for _ in 0..wheels_count {
        let name = cur.read_string("wheels.name")?.to_string();
        let file_name = cur.read_string("wheels.file_name")?.to_string();
        let dist_name = cur.read_string("wheels.dist_name")?.to_string();
        let dist_version = cur.read_string("wheels.dist_version")?.to_string();
        let size = cur.read_u64("wheels.size")?;
        let hash = cur.read_u64("wheels.hash")?;
        let fs_offset = cur.read_u64("wheels.fs_offset")?;
        wheels.push(WheelEntry { name, file_name, dist_name, dist_version, size, hash, fs_offset });
    }

    Ok(PypiSection { pypi, plugins, wheels })
}

pub fn wheel_bytes<'a>(pypi_payload: &'a [u8], entry: &WheelEntry) -> Option<&'a [u8]> {
    let start = entry.fs_offset as usize;
    let end = start.checked_add(entry.size as usize)?;
    pypi_payload.get(start..end)
}
