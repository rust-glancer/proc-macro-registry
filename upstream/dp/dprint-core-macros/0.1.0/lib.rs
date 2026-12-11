use dprint_core::formatting::StringContainer;
use dprint_core_macros::sc;

pub const PREFIX: &StringContainer<'static> = sc!("prefix	");
pub const RAW: &StringContainer<'static> = sc!(r#"suffix"#);
