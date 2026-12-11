use rasn::{AsnType, Decode, Encode};

#[derive(AsnType, Decode, Encode)]
#[rasn(delegate)]
pub struct Count(pub u32);

#[derive(AsnType, Decode, Encode)]
#[rasn(set, automatic_tags)]
pub struct Reading {
    pub count: Count,
    #[rasn(default)]
    pub active: bool,
}

pub fn reading_tag() -> rasn::types::Tag {
    Reading::TAG
}

pub fn to_der(value: &Reading) -> Result<Vec<u8>, rasn::error::EncodeError> {
    rasn::der::encode(value)
}

pub fn from_der(bytes: &[u8]) -> Result<Reading, rasn::error::DecodeError> {
    rasn::der::decode(bytes)
}

#[derive(AsnType, Decode, Encode)]
#[rasn(choice, automatic_tags)]
pub enum Alternative {
    Count(Count),
    Active(bool),
}

#[derive(AsnType, Decode, Encode, Clone, Copy, Debug, PartialEq)]
#[rasn(enumerated)]
pub enum State {
    Active,
    Inactive,
}
