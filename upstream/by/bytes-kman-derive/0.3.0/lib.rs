use bytes_kman::prelude::{Bytes, TBuffer, TBytes};

#[derive(Bytes)]
pub struct Packet<T> {
    id: u32,
    data: T,
    tail: u64,
}

#[derive(Bytes)]
pub struct Pair(String, u32);

#[derive(Bytes)]
pub enum Priority {
    Low,
    High,
}

pub fn check(buffer: &mut TBuffer) -> Option<Packet<u32>> {
    Packet::from_bytes(buffer)
}

#[derive(Bytes)]
pub enum Message {
    Empty,
    Data(u32),
    Status { code: u16 },
}

pub fn message(buffer: &mut TBuffer) -> Option<Message> {
    Message::from_bytes(buffer)
}
