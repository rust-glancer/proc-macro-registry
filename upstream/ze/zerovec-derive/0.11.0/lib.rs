use zerovec::ule::{AsULE, VarULE, ULE};

#[repr(C, packed)]
#[derive(Clone, Copy, PartialEq, Eq, zerovec_derive::ULE)]
pub struct Bytes(u8, u8);

#[repr(transparent)]
#[derive(zerovec_derive::VarULE)]
pub struct RawName(str);

#[zerovec::make_ule(PairULE)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pair {
    pub left: u16,
    right: u32,
}

#[zerovec::make_ule(KindULE)]
#[zerovec::skip_derive(ZeroMapKV, Ord)]
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Input = 0,
    Output = 1,
}

#[zerovec::make_varule(NameULE)]
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Name<'a>(pub &'a str);

pub fn signatures(pair: Pair, bytes: &[u8]) -> Result<PairULE, zerovec::ule::UleError> {
    Bytes::validate_bytes(bytes)?;
    RawName::validate_bytes(bytes)?;
    let _ = NameULE::parse_bytes(bytes)?;
    let _ = Kind::new_from_u8(1);
    Ok(pair.to_unaligned())
}

#[zerovec::make_ule(CodeULE)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Code(pub u32);

pub fn decode(code: CodeULE) -> Code {
    Code::from_unaligned(code)
}
