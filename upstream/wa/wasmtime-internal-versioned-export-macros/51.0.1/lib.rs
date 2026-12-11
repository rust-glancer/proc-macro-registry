use wasmtime_internal_versioned_export_macros::{
    versioned_export, versioned_stringify_ident, versioned_suffix,
};

#[versioned_export]
pub extern "C" fn bridge(value: u64) -> u64 {
    value
}

mod imports {
    use wasmtime_internal_versioned_export_macros::versioned_link;

    unsafe extern "C" {
        #[versioned_link]
        pub(crate) fn bridge(value: u64) -> u64;
    }
}

pub const SYMBOL: &str = versioned_stringify_ident!(bridge);
pub const SUFFIX: &str = versioned_suffix!();

pub fn import() -> unsafe extern "C" fn(u64) -> u64 {
    imports::bridge
}
