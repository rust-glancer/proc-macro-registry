#[derive(ssz::Codec, ssz::Encode, ssz::Decode)]
pub struct Packet {
    pub id: u64,
    pub length: u32,
}
