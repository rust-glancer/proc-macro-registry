pub const DATE: ::compile_time::__re_exports::time::Date = compile_time::date!();
pub const DATE_STR: &'static str = compile_time::date_str!();
pub const DATETIME: ::compile_time::__re_exports::time::OffsetDateTime = compile_time::datetime!();
pub const DATETIME_STR: &'static str = compile_time::datetime_str!();
pub const TIME: ::compile_time::__re_exports::time::Time = compile_time::time!();
pub const TIME_STR: &'static str = compile_time::time_str!();
pub const RUSTC_VERSION: ::compile_time::Version = compile_time::rustc_version!();
pub const RUSTC_VERSION_BUILD: &'static str = compile_time::rustc_version_build!();
pub const RUSTC_VERSION_PRE: &'static str = compile_time::rustc_version_pre!();
pub const RUSTC_VERSION_STR: &'static str = compile_time::rustc_version_str!();
#[cfg(unix)]
pub const COMMAND_STR: &'static str = compile_time::command_str!("echo", "ok");
#[cfg(unix)]
pub const COMMAND_BYTES: &'static [u8; 3] = compile_time::command_bytes!("echo", "ok");
