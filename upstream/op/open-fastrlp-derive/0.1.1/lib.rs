use open_fastrlp::{Decodable, Encodable, MaxEncodedLenAssoc};
use open_fastrlp_derive::{
    RlpDecodable, RlpDecodableWrapper, RlpEncodable, RlpEncodableWrapper, RlpMaxEncodedLen,
};

#[derive(RlpEncodable, RlpDecodable, RlpMaxEncodedLen)]
pub struct Pair {
    pub a: u8,
    pub b: u64,
}

#[derive(RlpEncodableWrapper, RlpDecodableWrapper)]
pub struct Wrapper(pub Pair);

pub fn length(pair: &Pair) -> (usize, usize) {
    (pair.length(), Pair::LEN)
}

pub fn decode(input: &mut &[u8]) -> Result<Wrapper, open_fastrlp::DecodeError> {
    Wrapper::decode(input)
}
