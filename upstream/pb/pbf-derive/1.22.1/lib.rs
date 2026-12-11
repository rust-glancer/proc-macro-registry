use pbf::{BitCast, ProtoRead, ProtoWrite, Protobuf};

#[derive(BitCast)]
pub enum Kinds {
    Hello = 1,
    Goodbye = 2,
}

#[derive(Default, ProtoRead, ProtoWrite)]
pub struct Msg {
    #[pbf(tag = 1, signed)]
    pub value: i32,
    #[pbf(tag = 2)]
    pub greeting: String,
}

pub fn kind(code: u64) -> u64 {
    Kinds::from_u64(code).to_u64()
}

pub fn write(message: &Msg, protobuf: &mut Protobuf) {
    message.write(protobuf);
}

pub fn read(message: &mut Msg, tag: u64, protobuf: &mut Protobuf) {
    message.read(tag, protobuf);
}
