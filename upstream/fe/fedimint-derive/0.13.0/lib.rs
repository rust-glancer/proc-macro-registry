use fedimint_core::encoding::{Decodable, DecodeError, Encodable};
use fedimint_core::module::registry::ModuleDecoderRegistry;

#[derive(Debug, PartialEq, Encodable, Decodable)]
pub struct Header {
    pub version: u16,
    pub tag: u64,
}

#[derive(Debug, PartialEq, Encodable, Decodable)]
pub struct Pair(pub u16, pub u64);

#[derive(Debug, PartialEq, Encodable, Decodable)]
pub enum Update {
    #[encodable(index = 8)]
    Delta(Header),
    #[encodable(index = 10)]
    Ping,
    #[encodable_default]
    Default { variant: u64, bytes: Vec<u8> },
}

pub fn exercise() -> Result<(), DecodeError> {
    let modules = ModuleDecoderRegistry::default();
    let message = Update::Delta(Header { version: 1, tag: 5 });
    assert_eq!(
        Update::consensus_decode_whole(&message.consensus_encode_to_vec(), &modules)?,
        message,
    );

    let pair = Pair(4, 7);
    assert_eq!(
        Pair::consensus_decode_whole(&pair.consensus_encode_to_vec(), &modules)?,
        pair,
    );

    let unknown = Update::Default {
        variant: 11,
        bytes: vec![3, 9],
    };
    assert_eq!(
        Update::consensus_decode_whole(&unknown.consensus_encode_to_vec(), &modules)?,
        unknown,
    );
    Ok(())
}
