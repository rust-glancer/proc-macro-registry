use cyfs_base::{
    BuckyError, BuckyErrorCode, BuckyResult, ProtobufDecode, ProtobufEmptyDecode,
    ProtobufEmptyEncode, ProtobufEncode, ProtobufTransform, RawDecode, RawEncode, RawEncodePurpose,
};
#[derive(Clone, PartialEq, prost::Message)]
pub struct Timestamp {
    #[prost(int64, tag = "1")]
    pub seconds: i64,
    #[prost(int32, tag = "2")]
    pub nanos: i32,
}

#[derive(RawEncode, RawDecode)]
pub struct Packet {
    pub value: u32,
}

#[derive(Default, ProtobufEmptyEncode, ProtobufEmptyDecode)]
pub struct Empty;

#[derive(ProtobufTransform, ProtobufEncode, ProtobufDecode)]
#[cyfs_protobuf_type(Timestamp)]
pub struct PointInTime {
    pub seconds: i64,
    pub nanos: i32,
}

pub fn decode_packet(bytes: &[u8]) -> BuckyResult<Packet> {
    Packet::raw_decode(bytes).map(|(packet, _)| packet)
}
