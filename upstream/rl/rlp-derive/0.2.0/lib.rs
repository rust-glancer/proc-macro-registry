use rlp_derive::{
    RlpDecodable as DecodeList, RlpDecodableWrapper as DecodeSingle, RlpEncodable as EncodeList,
    RlpEncodableWrapper as EncodeSingle,
};

#[derive(Debug, PartialEq, DecodeList, EncodeList)]
pub struct Packet {
    pub id: u8,
    #[rlp(default)]
    pub extra: Option<Vec<u8>>,
}

#[derive(Debug, PartialEq, DecodeSingle, EncodeSingle)]
pub struct Id(pub u8);

#[test]
fn callers_can_use_wrapped_and_list_traits() {
    let id = Id(9);
    assert_eq!(rlp::decode::<Id>(&rlp::encode(&id)).unwrap(), id);

    let mut encoded = rlp::RlpStream::new_list(1);
    encoded.append(&9u8);
    let packet: Packet = rlp::decode(&encoded.out()).unwrap();
    assert_eq!(packet, Packet { id: 9, extra: None });
    let _: rlp::RlpStream = rlp::RlpStream::new();
    let _ = rlp::encode(&packet);
}
