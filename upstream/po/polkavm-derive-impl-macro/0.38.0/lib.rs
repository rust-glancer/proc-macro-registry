#[polkavm_derive::polkavm_define_abi]
pub mod abi {}

#[polkavm_derive::polkavm_import(abi = crate::abi)]
extern "C" {
    pub fn external(value: u32) -> u32;
}

#[polkavm_derive::polkavm_export(abi = crate::abi)]
pub fn compute(value: u32) -> u32 {
    value + 1
}
