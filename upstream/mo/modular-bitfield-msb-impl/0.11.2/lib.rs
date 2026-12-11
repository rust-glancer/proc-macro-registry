use modular_bitfield_msb::prelude::*;

#[bitfield]
pub struct Packet {
    #[skip(setters)]
    pub flags: B4,
    #[skip]
    padding: B4,
}

pub fn parse(bits: [u8; 1]) -> u8 {
    Packet::from_bytes(bits).flags()
}

#[bitfield(filled = false)]
pub struct PartialPacket {
    pub first: bool,
    pub value: B2,
}

pub fn checked(bits: [u8; 1]) -> Result<PartialPacket, modular_bitfield_msb::error::OutOfBounds> {
    Ok(PartialPacket::from_bytes(bits)?.with_value_checked(2)?)
}

#[derive(BitfieldSpecifier)]
pub enum State {
    Idle,
    Busy,
}

#[derive(BitfieldSpecifier)]
#[bits = 3]
pub enum Sparse {
    Idle = 0,
    Busy = 5,
    Done = 7,
}

const _: () = assert!(State::BITS == 1 && Sparse::BITS == 3);

#[bitfield]
#[derive(BitfieldSpecifier)]
pub struct Inner {
    pub first: B4,
    pub second: B4,
}

#[bitfield]
pub struct Outer {
    pub inner: Inner,
}

pub fn nested(value: Outer) -> Inner {
    value.inner()
}

#[bitfield]
#[repr(u16)]
pub struct Word {
    pub high: B8,
    pub low: B8,
}

pub fn roundtrip(value: u16) -> u16 {
    u16::from(Word::from(value))
}
