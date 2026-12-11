use binary_serde::{binary_serde_bitfield, BinarySerde, BitfieldBitOrder};

#[derive(BinarySerde)]
pub struct Record {
    pub id: u32,
    pub flag: u8,
}

#[derive(Clone, Copy, BinarySerde)]
#[repr(u8)]
pub enum Mode {
    Off,
    On,
}

#[binary_serde_bitfield(order = BitfieldBitOrder::LsbFirst)]
pub struct Packed {
    #[bits(3)]
    pub lower: u8,
    #[bits(5)]
    pub upper: u8,
}
