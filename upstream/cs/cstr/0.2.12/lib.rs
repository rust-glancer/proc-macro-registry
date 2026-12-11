use core::ffi::CStr;
use cstr::cstr;

pub const LABEL: &CStr = cstr!(label);
pub const RAW_BYTES: &CStr = cstr!(b"hello\xff");
pub const TEXT: &CStr = cstr!(r#"hello"#);
