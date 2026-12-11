use bit_manager::data::BitStore;
use bit_manager::{BitRead, BitWrite, Result};

#[derive(bit_manager_derive::BitStore)]
pub struct Packet {
    pub size: u16,
    pub last: bool,
}

#[derive(bit_manager_derive::BitStore)]
pub struct Word(pub u16, pub bool, pub u8);

pub fn read<R: BitRead>(reader: &mut R) -> Result<Packet> {
    Packet::read_from(reader)
}

pub fn write<W: BitWrite>(word: &Word, writer: &mut W) -> Result<()> {
    word.write_to(writer)
}
