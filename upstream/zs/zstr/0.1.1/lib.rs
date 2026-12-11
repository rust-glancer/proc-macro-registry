use std::ffi::CStr;
use zstr::zstr;

pub const UTF_8: &CStr = zstr!("ready 🎉");
pub const RAW_BYTES: &CStr = zstr!(b"raw\x20bytes");
