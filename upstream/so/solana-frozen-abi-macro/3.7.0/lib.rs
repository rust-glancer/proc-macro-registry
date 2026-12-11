use solana_frozen_abi_macro::{AbiEnumVisitor, AbiExample, StableAbi, StableAbiSample};

#[derive(StableAbi, StableAbiSample, AbiExample)]
pub struct Packet {
    #[stable_abi_sample(skip)]
    pub count: u32,
}

#[derive(serde::Serialize, AbiExample, AbiEnumVisitor)]
pub enum Flags {
    Empty,
    Value(u32),
}
