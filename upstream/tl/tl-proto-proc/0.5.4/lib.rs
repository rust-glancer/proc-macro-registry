use tl_proto::{id as constructor_id, TlRead as ReadPacket, TlWrite as WritePacket};

const YES_ID: u32 = constructor_id!("boolTrue", scheme_inline = "boolTrue = Bool;");

#[derive(Debug, PartialEq, ReadPacket, WritePacket)]
#[tl(boxed, id = "boolTrue", scheme_inline = "boolTrue = Bool;")]
pub struct Yes;

#[derive(Debug, PartialEq, ReadPacket, WritePacket)]
pub struct Range {
    start: i32,
    end: i32,
}

#[test]
fn boxed_and_bare_packets_round_trip() {
    assert_eq!(Yes::TL_ID, YES_ID);
    assert_eq!(
        tl_proto::deserialize::<Yes>(&tl_proto::serialize(&Yes)).unwrap(),
        Yes
    );
    let range = Range { start: 7, end: 9 };
    assert_eq!(
        tl_proto::deserialize::<Range>(&tl_proto::serialize(&range)).unwrap(),
        range
    );
}
