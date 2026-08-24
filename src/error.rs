pub const CRUL_OK: i32 = 0;
pub const CRUL_ERR_NULL_ARG: i32 = -1;
pub const CRUL_ERR_INVALID_UTF8: i32 = -2;
pub const CRUL_ERR_IO: i32 = -3;
pub const CRUL_ERR_BAD_FORMAT: i32 = -4;
pub const CRUL_ERR_NOT_FOUND: i32 = -5;
pub const CRUL_ERR_OUT_OF_RANGE: i32 = -6;
pub const CRUL_ERR_DECOMPRESS: i32 = -7;

use crate::document::OpenError;
use crate::plugin::PluginError;

pub fn code_for_plugin_error(err: &PluginError) -> i32 {
    match err {
        PluginError::Open(OpenError::Io(_)) => CRUL_ERR_IO,
        PluginError::Open(_) => CRUL_ERR_BAD_FORMAT,
        PluginError::Decode(_) => CRUL_ERR_BAD_FORMAT,
    }
}
