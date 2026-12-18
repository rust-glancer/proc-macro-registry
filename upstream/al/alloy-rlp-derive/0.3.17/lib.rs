use alloy_rlp::{
    RlpDecodable as DecodeList, RlpDecodableWrapper as DecodeSingle, RlpEncodable as EncodeList,
    RlpEncodableWrapper as EncodeSingle, RlpMaxEncodedLen as Bounded,
};

#[derive(Debug, PartialEq, DecodeList, EncodeList)]
#[rlp(trailing(no_gaps))]
pub struct Packet {
    pub id: u16,
    pub payload: Option<u8>,
}

#[derive(Debug, PartialEq, DecodeSingle, EncodeSingle)]
pub struct Id<T>(pub T);

#[derive(EncodeList, DecodeList, Bounded)]
pub struct Counters {
    pub count: u32,
    #[rlp(skip, default)]
    pub scratch: String,
}

#[test]
fn aliases_expose_the_list_wrapper_and_length_traits() {
    use alloy_rlp::{Decodable, Encodable, MaxEncodedLenAssoc};

    for payload in [Some(7), None] {
        let packet = Packet { id: 5, payload };
        let encoded = alloy_rlp::encode(&packet);
        assert_eq!(Packet::decode(&mut encoded.as_slice()).unwrap(), packet);
    }

    let raw = alloy_rlp::encode(Id(9u8));
    assert_eq!(Id::<u8>::decode(&mut raw.as_slice()).unwrap(), Id(9));

    let counters = Counters {
        count: 5,
        scratch: "temporary".into(),
    };
    assert!(counters.length() <= Counters::LEN);
    let raw = alloy_rlp::encode(&counters);
    assert!(Counters::decode(&mut raw.as_slice())
        .unwrap()
        .scratch
        .is_empty());
}

#[derive(EncodeList, DecodeList, Bounded)]
pub struct Frame<A: Copy, B, const N: usize = 3>(pub A, pub B, pub [u8; N])
where
    B: Clone;

#[derive(EncodeSingle, DecodeSingle)]
pub struct Wrapper<A: Copy, B: Clone, const N: usize>(pub Frame<A, B, N>);

#[test]
fn mixed_parameters_work_for_both_list_and_wrapper() {
    use alloy_rlp::{Decodable, Encodable, MaxEncodedLenAssoc};

    let frame = Frame(1u8, 2u16, [3u8; 4]);
    assert!(frame.length() <= Frame::<u8, u16, 4>::LEN);
    let raw = alloy_rlp::encode(Wrapper(frame));
    let Wrapper(Frame(a, b, bytes)) = Wrapper::<u8, u16, 4>::decode(&mut raw.as_slice()).unwrap();
    assert_eq!((a, b, bytes), (1, 2, [3; 4]));
}
