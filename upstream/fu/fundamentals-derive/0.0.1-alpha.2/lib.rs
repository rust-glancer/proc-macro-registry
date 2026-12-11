use fundamentals::core::{FromWire, ToWire};
use fundamentals_derive::{DecodeWire, EncodeWire};
use std::io::{Read, Write};

#[derive(EncodeWire, DecodeWire)]
pub struct Packet {
    #[msg_type = 257]
    pub tag: u16,
    pub count: u16,
}
