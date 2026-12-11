use oxicode::{BorrowDecode, Decode, Encode};

#[derive(Encode, Decode)]
#[oxicode(tag_type = "u8", decode_context_generic)]
pub enum Packet {
    Data(#[oxicode(bytes)] Vec<u8>),
}

#[derive(BorrowDecode)]
pub struct Name<'s>(pub &'s str);

pub fn can_decode<Context, T: Decode<Context>>() {}

pub fn check() {
    can_decode::<(), Packet>();
}

#[derive(oxicode::Encode, oxicode::Decode, oxicode::BorrowDecode)]
pub struct GenericPacket<T>(pub T);

fn codecs<T: Encode + Decode<()> + for<'de> oxicode::de::BorrowDecode<'de, ()>>() {}

const _: fn() = codecs::<GenericPacket<u32>>;
