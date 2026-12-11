use fastrlp::{Decodable, DecodableWrapper, Encodable, EncodableWrapper, MaxEncodedLen};

#[derive(Encodable, Decodable, MaxEncodedLen)]
pub struct Record {
    pub one: u64,
    pub two: u16,
}

#[derive(EncodableWrapper, DecodableWrapper)]
pub struct Id(pub u64);
