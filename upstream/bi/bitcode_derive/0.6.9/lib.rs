use bitcode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Packet<'a> {
    pub id: u32,
    pub label: &'a str,
    #[bitcode(skip)]
    pub local: String,
}

pub fn encode(packet: &Packet<'_>) -> Vec<u8> {
    bitcode::encode(packet)
}

pub fn decode(bytes: &[u8]) -> Result<Packet<'_>, bitcode::Error> {
    bitcode::decode(bytes)
}
