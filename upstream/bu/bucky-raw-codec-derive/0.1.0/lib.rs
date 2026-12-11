use bucky_raw_codec::{CodecResult, RawDecode, RawEncode};

#[derive(RawEncode, RawDecode)]
pub struct Packet {
    pub value: u32,
}

#[derive(prost::Message)]
pub struct Wire {
    #[prost(uint32, tag = "1")]
    pub value: u32,
}

#[derive(
    bucky_raw_codec::ProtobufTransform,
    bucky_raw_codec::ProtobufEncode,
    bucky_raw_codec::ProtobufDecode,
)]
#[bucky_protobuf_type(Wire)]
pub struct Message {
    pub value: u32,
}

#[derive(Default, bucky_raw_codec::ProtobufEmptyEncode, bucky_raw_codec::ProtobufEmptyDecode)]
pub struct Empty;

pub fn measure(packet: &Packet) -> CodecResult<usize> {
    packet.raw_measure(&None)
}

pub fn read_message(data: &[u8]) -> CodecResult<(Message, &[u8])> {
    Message::raw_decode(data)
}

pub fn read_empty(data: &[u8]) -> CodecResult<(Empty, &[u8])> {
    Empty::raw_decode(data)
}

#[derive(bucky_raw_codec::ProtobufTransformType)]
#[bucky_protobuf_type(Wire)]
pub struct Hybrid(pub u32);

impl bucky_raw_codec::ProtobufTransform<&Hybrid> for Wire {
    fn transform(value: &Hybrid) -> CodecResult<Self> {
        Ok(Self { value: value.0 })
    }
}

impl bucky_raw_codec::ProtobufTransform<Wire> for Hybrid {
    fn transform(value: Wire) -> CodecResult<Self> {
        Ok(Self(value.value))
    }
}

pub fn wrap(value: &Hybrid) -> CodecResult<Option<Wire>> {
    bucky_raw_codec::ProtobufTransform::transform(value)
}
