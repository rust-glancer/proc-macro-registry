extern crate alloc;

use bitcoin::consensus::{Decodable, Encodable};

#[derive(bitcoin_consensus_derive::Decodable, bitcoin_consensus_derive::Encodable)]
pub struct Envelope {
    pub kind: u16,
    pub id: [u8; 4],
    pub offset: Option<u32>,
}

#[derive(bitcoin_consensus_derive::Decodable, bitcoin_consensus_derive::Encodable)]
pub struct Pair(pub u32, pub u64);

pub fn encode(value: &Envelope) -> Result<Vec<u8>, bitcoin::io::Error> {
    let mut bytes = Vec::new();
    value.consensus_encode(&mut bytes)?;
    Ok(bytes)
}

pub fn decode(mut bytes: &[u8]) -> Result<Envelope, bitcoin::consensus::encode::Error> {
    Envelope::consensus_decode(&mut bytes)
}
