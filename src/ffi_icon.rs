use std::ffi::c_char;
use std::os::raw::c_int;

use crate::error::{CRUL_ERR_BAD_FORMAT, CRUL_ERR_NOT_FOUND, CRUL_ERR_NULL_ARG, CRUL_OK};
use crate::ffi_core::{to_c_buffer, to_c_string, CrulPlugin};

#[unsafe(no_mangle)]
pub extern "C" fn crul_has_icon(plugin: *const CrulPlugin, out: *mut c_int) -> c_int {
    if plugin.is_null() || out.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    unsafe { *out = plugin.0.icon().is_some() as c_int };
    CRUL_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_icon_file_name(plugin: *const CrulPlugin, out: *mut *mut c_char) -> c_int {
    if plugin.is_null() || out.is_null() {
        return CRUL_ERR_NULL_ARG;
    }
    let plugin = unsafe { &*plugin };
    match plugin.0.icon() {
        Some(Ok(icon)) => {
            unsafe { *out = to_c_string(&icon.file_name) };
            CRUL_OK
        }
        Some(Err(_)) => CRUL_ERR_BAD_FORMAT,
        None => CRUL_ERR_NOT_FOUND,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_icon_data(
    plugin: *const CrulPlugin,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> c_int { if plugin.is_null() || out_ptr.is_null() || out_len.is_null() { return CRUL_ERR_NULL_ARG; }
    let plugin = unsafe { &*plugin };
    match plugin.0.icon() {
        Some(Ok(icon)) => { to_c_buffer(icon.data, out_ptr, out_len); CRUL_OK }
        Some(Err(_)) => CRUL_ERR_BAD_FORMAT,
        None => CRUL_ERR_NOT_FOUND,
    }
}
