use prost::Message;
use prpc_serde_bytes::prpc_serde_bytes;
use serde::{Deserialize, Serialize};

#[prpc_serde_bytes]
#[derive(Deserialize, Message, Serialize)]
pub struct Packet {
    #[prost(bytes = "vec", tag = "1")]
    pub data: Vec<u8>,
    #[prost(bytes = "vec", optional, tag = "2")]
    pub optional_data: Option<Vec<u8>>,
    #[prost(bytes = "vec", repeated, tag = "3")]
    pub repeated_data: Vec<Vec<u8>>,
    #[prost(uint32, repeated, tag = "4")]
    pub values: Vec<u32>,
}
