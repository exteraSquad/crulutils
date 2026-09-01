use std::ffi::{c_char, CStr};
use std::os::raw::c_int;

use crate::error::{CRUL_ERR_BAD_FORMAT, CRUL_ERR_INVALID_UTF8, CRUL_ERR_NOT_FOUND, CRUL_ERR_NULL_ARG, CRUL_ERR_OUT_OF_RANGE, CRUL_OK};
use crate::ffi_core::{to_c_buffer, to_c_string, CrulPlugin};

#[unsafe(no_mangle)]
pub extern "C" fn crul_has_pypi(plugin: *const CrulPlugin, out: *mut c_int) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.pypi.is_some() as c_int };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    unsafe { *out = pypi.pypi.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_name_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.pypi.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.name) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_version_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.pypi.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.version) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_metadata_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.pypi.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.metadata) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_plugins_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    unsafe { *out = pypi.plugins.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_plugins_name_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.plugins.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.name) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_plugins_url_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.plugins.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.url) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_plugins_version_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.plugins.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.version) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    unsafe { *out = pypi.wheels.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_name_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.name) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_file_name_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.file_name) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_dist_name_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.dist_name) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_dist_version_at(plugin: *const CrulPlugin, index: usize, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.dist_version) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_size_at(plugin: *const CrulPlugin, index: usize, out: *mut u64) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = entry.size };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_hash_at(plugin: *const CrulPlugin, index: usize, out: *mut u64) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = entry.hash };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_data_at(
    plugin: *const CrulPlugin,
    index: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int { if plugin.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    let Some(data) = plugin.0.wheel_bytes(entry) else { return CRUL_ERR_BAD_FORMAT; };
    to_c_buffer(data, out_ptr, out_len);
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_data_get(
    plugin: *const CrulPlugin,
    name: *const c_char,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    if plugin.is_null() || name.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let name = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(name) => name,
        Err(_) => return CRUL_ERR_INVALID_UTF8,
    };

    let Some(entry) = plugin.0.find_wheel_entry(name) else { return CRUL_ERR_NOT_FOUND; };
    let Some(data) = plugin.0.wheel_bytes(entry) else { return CRUL_ERR_BAD_FORMAT; };
    to_c_buffer(data, out_ptr, out_len);
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_pypi_wheels_verify_at(plugin: *const CrulPlugin, index: usize, out: *mut c_int) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(pypi) = &plugin.0.pypi else { return CRUL_ERR_NOT_FOUND; };
    let Some(entry) = pypi.wheels.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    let Some(data) = plugin.0.wheel_bytes(entry) else { return CRUL_ERR_BAD_FORMAT; };
    unsafe { *out = crate::plugin::Plugin::verify_hash(data, entry.hash) as c_int };
    CRUL_OK
}
