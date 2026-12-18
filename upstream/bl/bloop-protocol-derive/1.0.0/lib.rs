use bloop_protocol::{Decode, Encode, MessageSet, Payload};

#[derive(Encode, Decode, Payload)]
#[bloop(opcode = 0x80)]
pub struct Reply {
    #[bloop(count = u8)]
    pub bytes: Vec<u8>,
}

#[derive(MessageSet)]
pub enum Extension {
    Reply(Reply),
}

pub fn opcode() -> u8 {
    Extension::from(Reply { bytes: Vec::new() }).opcode()
}

#[derive(MessageSet)]
pub enum Envelope<T = bloop_protocol::frame::RawMessage> {
    Extension(T),
}

pub fn extension_opcode(envelope: &Envelope) -> u8 {
    envelope.opcode()
}
