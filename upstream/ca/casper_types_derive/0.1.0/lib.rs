use casper_types::bytesrepr::ToBytes;
use casper_types_derive::{CLTyped, FromBytes, ToBytes};

#[derive(CLTyped, FromBytes, ToBytes)]
pub struct Record {
    pub count: u32,
    pub active: bool,
}

#[derive(CLTyped)]
pub enum Status {
    Ready,
}
