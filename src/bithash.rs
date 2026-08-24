use std::os::raw::c_void;

unsafe extern "C" { fn bitHash_oneshot(data: *const c_void, len: usize, seed: u64) -> u64; }

pub fn hash(data: &[u8], seed: u64) -> u64 { unsafe { bitHash_oneshot(data.as_ptr() as *const c_void, data.len(), seed) } }
