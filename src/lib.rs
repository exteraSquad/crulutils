mod bithash;
mod cursor;
mod description;
mod document;
mod error;
mod ffi_core;
mod ffi_description;
mod ffi_fs;
mod ffi_icon;
mod ffi_pluginmeta;
mod ffi_pypi;
mod ffi_refmap;
mod ffi_zstdfs;
mod fs;
mod icon;
mod plugin;
mod pluginmeta;
mod pypi;
mod refmap;
mod section;
mod zstdfs;

pub const CRUL_API_VERSION: u32 = 2;

#[unsafe(no_mangle)]
pub extern "C" fn crul_api_version() -> u32 {
    CRUL_API_VERSION
}

pub use error::{
    CRUL_ERR_BAD_FORMAT, CRUL_ERR_DECOMPRESS, CRUL_ERR_INVALID_UTF8, CRUL_ERR_IO,
    CRUL_ERR_NOT_FOUND, CRUL_ERR_NULL_ARG, CRUL_ERR_OUT_OF_RANGE, CRUL_OK,
};
pub use ffi_core::{crul_close, crul_free_buffer, crul_free_string, crul_open, crul_open_bytes, CrulPlugin};
pub use ffi_description::{crul_description_count, crul_description_get, crul_description_locale_at, crul_description_text_at};
pub use ffi_fs::{crul_fs_count, crul_fs_data_at, crul_fs_data_get, crul_fs_hash_at, crul_fs_is_dir_at, crul_fs_path_at, crul_fs_size_at, crul_fs_verify_at};
pub use ffi_icon::{crul_has_icon, crul_icon_data, crul_icon_file_name};
pub use ffi_pluginmeta::{
    crul_meta_app_version, crul_meta_author, crul_meta_build_hash, crul_meta_desc_offset,
    crul_meta_extra_count, crul_meta_extra_get, crul_meta_extra_key, crul_meta_extra_value,
    crul_meta_icon_offset, crul_meta_id, crul_meta_is_release, crul_meta_sdk_version,
    crul_meta_title, crul_meta_version, crul_meta_version_num,
};
pub use ffi_pypi::{
    crul_has_pypi, crul_pypi_count, crul_pypi_metadata_at, crul_pypi_name_at,
    crul_pypi_plugins_count, crul_pypi_plugins_name_at, crul_pypi_plugins_url_at,
    crul_pypi_plugins_version_at, crul_pypi_version_at, crul_pypi_wheels_count,
    crul_pypi_wheels_data_at, crul_pypi_wheels_data_get, crul_pypi_wheels_dist_name_at,
    crul_pypi_wheels_dist_version_at, crul_pypi_wheels_file_name_at, crul_pypi_wheels_hash_at,
    crul_pypi_wheels_name_at, crul_pypi_wheels_size_at, crul_pypi_wheels_verify_at,
};
pub use ffi_refmap::{crul_refmap_count, crul_refmap_get, crul_refmap_key_at, crul_refmap_path_at};
pub use ffi_zstdfs::{
    crul_zstdfs_count, crul_zstdfs_data_at, crul_zstdfs_data_get, crul_zstdfs_hash_at,
    crul_zstdfs_level, crul_zstdfs_path_at, crul_zstdfs_size_at, crul_zstdfs_unpack_at,
    crul_zstdfs_unpack_get, crul_zstdfs_verify_at,
};
