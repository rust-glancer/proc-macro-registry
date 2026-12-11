use packbytes::{FromBytes, ToBytes, TryFromBytes};

#[derive(FromBytes, ToBytes)]
#[packbytes(be)]
pub struct Packet {
    pub number: u16,
    pub tag: [u8; 4],
}

#[derive(ToBytes, TryFromBytes)]
#[repr(u16)]
pub enum Kind {
    Alpha = 1,
    Beta = 2,
}
