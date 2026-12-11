use tetsy_rlp_derive::{RlpDecodable, RlpDecodableWrapper, RlpEncodable, RlpEncodableWrapper};

#[derive(RlpEncodable, RlpDecodable)]
pub struct Wire {
    pub number: u32,
    #[tetsy_rlp(default)]
    pub optional: Option<u32>,
}

#[derive(RlpEncodableWrapper, RlpDecodableWrapper)]
pub struct Tag(pub u32);

pub fn round_trip(item: &Wire) -> Result<Wire, tetsy_rlp::DecoderError> {
    tetsy_rlp::decode(&tetsy_rlp::encode(item))
}
