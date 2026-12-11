use pnet_macros::{packet, Packet};

#[derive(Packet)]
pub struct Frame {
    pub tag: u8,
    #[length_fn = "header_size"]
    pub header: Vec<u8>,
    #[payload]
    pub payload: Vec<u8>,
}

fn header_size(_: &FramePacket<'_>) -> usize {
    2
}

#[packet]
pub struct Payload {
    #[payload]
    pub bytes: Vec<u8>,
}

pub fn from_bytes(bytes: &[u8]) -> Option<FramePacket<'_>> {
    FramePacket::new(bytes)
}
