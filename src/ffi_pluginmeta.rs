use std::ffi::c_char;
use std::os::raw::c_int;

use crate::error::{CRUL_ERR_NULL_ARG, CRUL_ERR_NOT_FOUND, CRUL_ERR_OUT_OF_RANGE, CRUL_OK};
use crate::ffi_core::{to_c_string, CrulPlugin};

macro_rules! string_getter {
    ($name:ident, $field:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(plugin: *const CrulPlugin, out: *mut *mut c_char) -> c_int {
            if plugin.is_null() || out.is_null() {
                return CRUL_ERR_NULL_ARG;
            }
            let plugin = unsafe { &*plugin };
            unsafe { *out = to_c_string(&plugin.0.meta.$field) };
            CRUL_OK
        }
    };
}

string_getter!(crul_meta_title, title);
string_getter!(crul_meta_id, id);
string_getter!(crul_meta_version, version);
string_getter!(crul_meta_author, author);
string_getter!(crul_meta_app_version, app_version);
string_getter!(crul_meta_sdk_version, sdk_version);
string_getter!(crul_meta_build_hash, build_hash);

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_version_num(plugin: *const CrulPlugin, out: *mut u32) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.meta.version_num };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_is_release(plugin: *const CrulPlugin, out: *mut c_int) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.meta.is_release as c_int };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_extra_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.meta.extra.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_extra_key(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.meta.extra.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.key) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_extra_value(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.meta.extra.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.value) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_extra_get(
    plugin: *const CrulPlugin,
    key: *const c_char,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || key.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let key = match unsafe { std::ffi::CStr::from_ptr(key) }.to_str() {
        Ok(key) => key,
        Err(_) => return crate::error::CRUL_ERR_INVALID_UTF8,
    };

    match plugin.0.meta.extra.iter().find(|entry| entry.key == key) {
        Some(entry) => { unsafe { *out = to_c_string(&entry.value) };CRUL_OK }
        None => CRUL_ERR_NOT_FOUND,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_desc_offset(plugin: *const CrulPlugin, out: *mut u64) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.meta.desc_offset };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_meta_icon_offset(plugin: *const CrulPlugin, out: *mut u64) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    match plugin.0.meta.icon_offset {
        Some(offset) => { unsafe { *out = offset };CRUL_OK }
        None => CRUL_ERR_NOT_FOUND,
    }
}
