use clone_solana_frozen_abi_macro::{AbiEnumVisitor, AbiExample};

#[derive(AbiExample)]
pub struct Packet {
    pub count: u32,
}

#[derive(serde::Serialize, AbiExample, AbiEnumVisitor)]
pub enum Flags {
    Empty,
    Value(u32),
}

pub fn examples() -> (Packet, Flags) {
    use clone_solana_frozen_abi::abi_example::AbiExample;
    (Packet::example(), Flags::example())
}
