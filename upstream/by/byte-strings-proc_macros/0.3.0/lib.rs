use std::ffi::CStr;

use byte_strings::{c_str, concat_bytes};

pub const BYTES: &[u8; 12] = concat_bytes!("hello ", "world!");
pub const C_STRING: &CStr = c_str!("hello ", "world!\0");
