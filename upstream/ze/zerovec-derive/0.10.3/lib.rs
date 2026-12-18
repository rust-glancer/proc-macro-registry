use zerovec::ule::{VarULE, ULE};

#[repr(C, packed)]
#[derive(Clone, Copy, PartialEq, Eq, zerovec_derive::ULE)]
pub struct Bytes(u8, u8);

#[repr(transparent)]
#[derive(zerovec_derive::VarULE)]
pub struct RawName(str);

pub fn signatures(bytes: &[u8]) -> Result<(), zerovec::ZeroVecError> {
    Bytes::validate_byte_slice(bytes)?;
    RawName::validate_byte_slice(bytes)
}
