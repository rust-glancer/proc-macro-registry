use insim_core::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Packet {
    #[insim(pad_before = 2)]
    pub id: u16,
    #[insim(ascii(length = 12, trailing_nul), pad_after = 1)]
    pub tag: String,
    #[insim(codepage(length = 8, align_to = 4))]
    pub label: String,
}

#[derive(Encode, Decode)]
#[repr(u16)]
pub enum Kind {
    Small = 1,
    Large = 9,
}

#[derive(Encode)]
pub struct CachedPacket {
    pub id: u8,
    #[insim(skip)]
    pub cached: String,
}
