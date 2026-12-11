use rialo_frozen_abi_macro::{AbiEnumVisitor, AbiExample};

#[derive(AbiExample, serde::Serialize)]
pub struct Record {
    pub rounds: u64,
    pub enabled: bool,
}

#[derive(AbiExample, AbiEnumVisitor, serde::Serialize)]
pub enum State {
    Ready,
    Busy,
}
