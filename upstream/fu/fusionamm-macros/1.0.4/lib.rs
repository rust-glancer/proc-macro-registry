use fusionamm_macros::wasm_expose;

#[wasm_expose]
pub const MAX_TICKS: i32 = 1024;

#[wasm_expose]
pub struct Settings {
    pub name: String,
}

pub fn ticks() -> i32 {
    _MAX_TICKS()
}
