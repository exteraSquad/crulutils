use std::ffi::{c_char, CStr, CString};
use std::os::raw::c_int;

use crate::error::{code_for_plugin_error, CRUL_ERR_INVALID_UTF8, CRUL_ERR_NULL_ARG, CRUL_OK};
use crate::plugin::{self, Plugin};

pub struct CrulPlugin(pub(crate) Plugin);

#[unsafe(no_mangle)]
pub extern "C" fn crul_open(path: *const c_char, out_plugin: *mut *mut CrulPlugin) -> c_int {
    if path.is_null() || out_plugin.is_null() {
        return CRUL_ERR_NULL_ARG;
    }

    let path = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(path) => path,
        Err(_) => return CRUL_ERR_INVALID_UTF8,
    };

    match plugin::open(std::path::Path::new(path)) {
        Ok(plugin) => {
            let boxed = Box::new(CrulPlugin(plugin));
            unsafe { *out_plugin = Box::into_raw(boxed) };
            CRUL_OK
        }
        Err(err) => code_for_plugin_error(&err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_open_bytes(
    data: *const u8,
    data_len: usize,
    out_plugin: *mut *mut CrulPlugin,
) -> c_int {
    if data.is_null() || out_plugin.is_null() {
        return CRUL_ERR_NULL_ARG;
    }

    let bytes = unsafe { std::slice::from_raw_parts(data, data_len) }.to_vec();

    match plugin::open_bytes(bytes) {
        Ok(plugin) => {
            let boxed = Box::new(CrulPlugin(plugin));
            unsafe { *out_plugin = Box::into_raw(boxed) };
            CRUL_OK
        }
        Err(err) => code_for_plugin_error(&err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_close(plugin: *mut CrulPlugin) {
    if plugin.is_null() { return; }
    drop(unsafe { Box::from_raw(plugin) });
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_free_string(s: *mut c_char) {
    if s.is_null() { return; }
    drop(unsafe { CString::from_raw(s) });
}

#[unsafe(no_mangle)]
pub extern "C" fn crul_free_buffer(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    drop(unsafe { Vec::from_raw_parts(ptr, len, len) });
}

pub(crate) fn to_c_string(value: &str) -> *mut c_char {
    match CString::new(value) {
        Ok(cstring) => cstring.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

pub(crate) fn to_c_buffer(data: &[u8], out_ptr: *mut *mut u8, out_len: *mut usize) {
    let mut boxed: Box<[u8]> = data.to_vec().into_boxed_slice();
    let len = boxed.len();
    let ptr = boxed.as_mut_ptr();
    std::mem::forget(boxed);
    unsafe {
        *out_ptr = ptr;
        *out_len = len;
    }
}
