use forjar_contracts_macros::{contract, ensures, invariant, requires};

#[requires(value > 0)]
pub fn identity(value: u32) -> u32 {
    value
}

#[ensures(ret > 0)]
pub fn default_value() -> u32 {
    1
}

#[invariant(value > 0)]
pub fn stable(value: u32) -> u32 {
    value
}

#[contract("example", equation = "value")]
pub fn named() -> u32 {
    1
}
