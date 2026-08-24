use std::ffi::{c_char, CStr};
use std::os::raw::c_int;

use crate::error::{CRUL_ERR_INVALID_UTF8, CRUL_ERR_NOT_FOUND, CRUL_ERR_NULL_ARG, CRUL_ERR_OUT_OF_RANGE, CRUL_OK};
use crate::ffi_core::{to_c_string, CrulPlugin};

#[unsafe(no_mangle)]
pub extern "C" fn crul_refmap_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() {
        return CRUL_ERR_NULL_ARG;
    }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.refmap.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_refmap_key_at(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.refmap.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.key) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_refmap_path_at(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.refmap.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.path) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_refmap_get(
    plugin: *const CrulPlugin,
    key: *const c_char,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || key.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let key = match unsafe { CStr::from_ptr(key) }.to_str() { Ok(key) => key, Err(_) => return CRUL_ERR_INVALID_UTF8, };

    match plugin.0.refmap_path(key) { Some(path) => { unsafe { *out = to_c_string(path) };CRUL_OK }
        None => CRUL_ERR_NOT_FOUND,
    }
}
