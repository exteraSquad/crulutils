use std::ffi::{c_char, CStr};
use std::os::raw::c_int;

use crate::error::{CRUL_ERR_INVALID_UTF8, CRUL_ERR_NOT_FOUND, CRUL_ERR_NULL_ARG, CRUL_ERR_OUT_OF_RANGE, CRUL_OK};
use crate::ffi_core::{to_c_string, CrulPlugin};

#[unsafe(no_mangle)]
pub extern "C" fn crul_description_count(plugin: *const CrulPlugin, out: *mut usize) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.description.len() };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_description_locale_at(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.description.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.locale) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_description_text_at(
    plugin: *const CrulPlugin,
    index: usize,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let Some(entry) = plugin.0.description.get(index) else { return CRUL_ERR_OUT_OF_RANGE; };
    unsafe { *out = to_c_string(&entry.text) };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_description_get(
    plugin: *const CrulPlugin,
    locale: *const c_char,
    out: *mut *mut c_char,
) -> c_int { if plugin.is_null() || locale.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    let locale = match unsafe { CStr::from_ptr(locale) }.to_str() {
        Ok(locale) => locale,
        Err(_) => return CRUL_ERR_INVALID_UTF8,
    };

    match plugin.0.description_text(locale) {
        Some(text) => {
            unsafe { *out = to_c_string(text) };
            CRUL_OK
        }
        None => CRUL_ERR_NOT_FOUND,
    }
}
