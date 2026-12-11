use externref::{Resource, externref};

pub struct Token;

#[externref]
pub extern "C" fn accept(_resource: &Resource<Token>, amount: u32) -> u32 {
    amount
}

#[externref(stubs)]
#[link(wasm_import_module = "fixture")]
unsafe extern "C" {
    pub fn register(amount: u32) -> u32;
}

pub fn accept_callback() -> fn(&Resource<Token>, u32) -> u32 {
    accept
}

#[cfg(not(target_family = "wasm"))]
pub fn register_callback() -> unsafe fn(u32) -> u32 {
    register
}
