use jam_codec as wire;
use wire::{
    CompactAs as CompactValue, Decode as Read, DecodeWithMemTracking as Track, Encode as Write,
    MaxEncodedLen as MaxLen,
};

#[derive(Write, Read, Track, MaxLen)]
#[codec(crate = wire)]
pub struct Packet {
    pub bytes: [u8; 3],
    #[codec(skip)]
    pub debug: bool,
}

#[derive(CompactValue)]
pub struct Value(#[codec(skip)] bool, u32);

#[derive(Write)]
#[codec(encode_bound(T: Write))]
pub struct Generic<T>(T);

#[test]
fn callers_can_use_generated_codec_traits() {
    fn can_track<T: wire::DecodeWithMemTracking>() {}
    fn encodes_like<T: wire::EncodeLike>() {}

    can_track::<Packet>();
    encodes_like::<Packet>();
    encodes_like::<Generic<u8>>();
    let bytes = Packet {
        bytes: [1, 2, 3],
        debug: true,
    }
    .encode();
    let packet = Packet::decode(&mut bytes.as_slice()).unwrap();
    assert_eq!(packet.bytes, [1, 2, 3]);
    assert!(!packet.debug);
    assert_eq!(Packet::max_encoded_len(), 3);

    let number = Value::decode_from(4).unwrap();
    let _: &u32 = number.encode_as();
    let _: Value = wire::Compact(number).into();
}

#[derive(Write, MaxLen)]
pub struct CompactPacket(#[codec(compact)] u32);

#[test]
fn reports_the_compact_field_length() {
    assert_eq!(
        CompactPacket::max_encoded_len(),
        <wire::Compact<u32> as MaxLen>::max_encoded_len(),
    );
}
