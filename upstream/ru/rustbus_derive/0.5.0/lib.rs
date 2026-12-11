use rustbus::{Marshal, Signature, Unmarshal};

#[derive(Marshal, Signature, Unmarshal)]
pub struct Packet<'a> {
    pub label: &'a str,
    pub count: u32,
}

#[derive(Marshal, Signature, Unmarshal)]
pub enum Payload {
    Text(String),
    Update { count: u32, active: bool },
}

pub fn signature() -> rustbus::signature::Type {
    Packet::signature()
}
