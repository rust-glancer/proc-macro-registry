use orca_whirlpools_macros::wasm_expose;

#[wasm_expose]
pub const COUNT: u32 = 42;

pub fn verifies_accessor() -> u32 {
    _COUNT()
}
