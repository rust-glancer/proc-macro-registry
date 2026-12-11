use elrond_codec::elrond_codec_derive::{
    NestedDecode, NestedEncode, TopDecode, TopDecodeOrDefault, TopEncode, TopEncodeOrDefault,
};
use elrond_codec::{DecodeDefault, EncodeDefault};

#[derive(NestedEncode, NestedDecode, TopEncode, TopDecode)]
pub struct Record {
    pub id: u32,
    pub enabled: bool,
}

#[derive(TopEncodeOrDefault, TopDecodeOrDefault)]
pub struct DefaultRecord {
    pub id: u32,
}

impl EncodeDefault for DefaultRecord {
    fn is_default(&self) -> bool {
        self.id == 0
    }
}

impl DecodeDefault for DefaultRecord {
    fn default() -> Self {
        Self { id: 0 }
    }
}

pub fn encode(value: &Record) -> Result<Vec<u8>, elrond_codec::EncodeError> {
    elrond_codec::top_encode_to_vec_u8(value)
}
