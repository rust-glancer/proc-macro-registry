use parity_codec::{Decode as ReadCodec, Encode as WriteCodec};

#[derive(Debug, PartialEq, ReadCodec, WriteCodec)]
pub enum Packet {
    #[codec(index = "7")]
    Value {
        #[codec(compact)]
        size: u32,
        #[codec(skip)]
        transient: bool,
    },
}

#[test]
fn legacy_decode_returns_option_and_defaults_skipped_fields() {
    let packet = Packet::Value {
        size: 3,
        transient: false,
    };
    let encoded = packet.encode();
    assert_eq!(encoded.first(), Some(&7));
    let mut bytes = encoded.as_slice();
    assert_eq!(Packet::decode(&mut bytes), Some(packet));
}

#[derive(ReadCodec, WriteCodec)]
pub struct Tag<const N: usize>(pub u32);
