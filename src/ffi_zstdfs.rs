use std::ffi::{c_char, CStr};
use std::os::raw::c_int;

use crate::error::{CRUL_ERR_BAD_FORMAT, CRUL_ERR_INVALID_UTF8, CRUL_ERR_NOT_FOUND, CRUL_ERR_NULL_ARG, CRUL_ERR_OUT_OF_RANGE, CRUL_OK};
use crate::ffi_core::{to_c_buffer, to_c_string, CrulPlugin};

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_level(plugin: *const CrulPlugin, out: *mut u8) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.zstdfs.zstd_level };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.zstdfs.entries.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_path_at(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.zstdfs.entries.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.relative_path) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_size_at(plugin: *const CrulPlugin, index: usize, out: *mut u64) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.zstdfs.entries.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = entry.size };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_hash_at(plugin: *const CrulPlugin, index: usize, out: *mut u64) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.zstdfs.entries.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = entry.hash };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_data_at(
    plugin: *const CrulPlugin,
    index: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int { if plugin.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.zstdfs.entries.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    let Some(data) = plugin.0.zstdfs_file_bytes(entry) else { return CRUL_ERR_BAD_FORMAT; };
    to_c_buffer(data, out_ptr, out_len);
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_data_get(
    plugin: *const CrulPlugin,
    relative_path: *const c_char,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    if plugin.is_null() || relative_path.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let relative_path = match unsafe { CStr::from_ptr(relative_path) }.to_str() {
        Ok(path) => path,
        Err(_) => return CRUL_ERR_INVALID_UTF8,
    };

    let Some(entry) = plugin.0.find_zstdfs_entry(relative_path) else { return CRUL_ERR_NOT_FOUND; };
    let Some(data) = plugin.0.zstdfs_file_bytes(entry) else { return CRUL_ERR_BAD_FORMAT; };
    to_c_buffer(data, out_ptr, out_len);
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_unpack_at(
    plugin: *const CrulPlugin,
    index: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    if plugin.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.zstdfs.entries.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    match plugin.0.zstdfs_file_decompressed(entry) {
        Some(Ok(data)) => {
            to_c_buffer(&data, out_ptr, out_len);
            CRUL_OK
        }
        Some(Err(_)) => crate::error::CRUL_ERR_DECOMPRESS,
        None => CRUL_ERR_BAD_FORMAT,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_unpack_get(
    plugin: *const CrulPlugin,
    relative_path: *const c_char,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    if plugin.is_null() || relative_path.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let relative_path = match unsafe { CStr::from_ptr(relative_path) }.to_str() {
        Ok(path) => path,
        Err(_) => return CRUL_ERR_INVALID_UTF8,
    };

    let Some(entry) = plugin.0.find_zstdfs_entry(relative_path) else { return CRUL_ERR_NOT_FOUND; };
    match plugin.0.zstdfs_file_decompressed(entry) {
        Some(Ok(data)) => {
            to_c_buffer(&data, out_ptr, out_len);
            CRUL_OK
        }
        Some(Err(_)) => crate::error::CRUL_ERR_DECOMPRESS,
        None => CRUL_ERR_BAD_FORMAT,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_zstdfs_verify_at(plugin: *const CrulPlugin, index: usize, out: *mut c_int) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.zstdfs.entries.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    let Some(data) = plugin.0.zstdfs_file_bytes(entry) else { return CRUL_ERR_BAD_FORMAT; };
    unsafe { *out = crate::plugin::Plugin::verify_hash(data, entry.hash) as c_int };
    CRUL_OK
}
