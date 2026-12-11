pub const PRESENT: Option<&str> = include_optional::include_str_optional!("data.txt");
pub const MISSING: Option<&str> = include_optional::include_str_optional!("absent.txt");

pub const MISSING_EXPRESSION: Option<u32> = include_optional::include_optional!("absent.rs");
pub const PRESENT_BYTES: Option<&[u8]> = include_optional::include_bytes_optional!("data.txt");
