use bebytes::{BeBytes, BeBytesError, Bytes};

#[derive(BeBytes)]
pub struct Packet {
    #[bits(3)]
    pub kind: u8,
    #[bits(5)]
    pub flags: u8,
    pub size: u16,
    #[FromField(size)]
    pub payload: Vec<u8>,
}

#[derive(BeBytes, Clone, Copy)]
#[bebytes(flags(u16))]
pub enum Flags {
    Read = 1,
    Write = 2,
}

pub fn packet(payload: Vec<u8>) -> Result<Bytes, BeBytesError> {
    Packet::new(1, 2, payload.len() as u16, payload).to_le_bytes_optimal()
}

pub fn flags() -> Option<u16> {
    Flags::from_bits(Flags::Read | Flags::Write)
}
