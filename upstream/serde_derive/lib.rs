use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod codec {
    use super::*;
    pub fn serialize<S: Serializer>(v: &u32, s: S) -> Result<S::Ok, S::Error> { v.serialize(s) }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> { u32::deserialize(d) }
}

#[derive(Serialize, Deserialize)]
pub struct Packet { #[serde(rename = "wire", with = "codec")] pub value: u32 }
