use extism_convert::{FromBytes, FromBytesOwned, Json, ToBytes};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, FromBytes, ToBytes)]
#[encoding(Json)]
pub struct Packet<T> {
    body: T,
}

pub fn round_trip(packet: Packet<u32>) -> Result<Packet<u32>, extism_convert::Error> {
    Packet::from_bytes_owned(&packet.to_bytes()?)
}

#[derive(Serialize, ToBytes)]
#[encoding(Json)]
pub struct Borrowed<'a> {
    pub text: &'a str,
}

pub fn encode_borrowed(input: Borrowed<'_>) -> Result<Vec<u8>, extism_convert::Error> {
    input.to_bytes()
}
