use modular_bitfield::prelude::*;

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

pub fn checked(bits: [u8; 1]) -> Result<PartialPacket, modular_bitfield::error::OutOfBounds> {
    Ok(PartialPacket::from_bytes(bits)?.with_value_checked(2)?)
}

#[derive(Specifier)]
pub enum State {
    Idle,
    Busy,
}

#[derive(Specifier)]
#[bits = 3]
pub enum Sparse {
    Idle = 0,
    Busy = 5,
    Done = 7,
}

const _: () = assert!(State::BITS == 1 && Sparse::BITS == 3);

#[cfg(feature = "check-negative")]
pub fn read_only(mut value: Packet) {
    value.set_flags(1); // expected-error E0599
}

#[bitfield]
#[derive(Specifier)]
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
