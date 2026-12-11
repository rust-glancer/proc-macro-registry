use rustifact::ToTokenStream;

pub struct StaticPacket {
    pub data: &'static str,
}

#[derive(ToTokenStream)]
#[OutType(StaticPacket)]
pub struct Packet {
    pub data: String,
}

#[derive(ToTokenStream)]
pub enum State {
    Empty,
    Ready,
}
