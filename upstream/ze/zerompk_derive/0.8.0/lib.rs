use zerompk::{FromMessagePack, ToMessagePack};

#[derive(ToMessagePack, FromMessagePack)]
#[msgpack(map)]
pub struct Message {
    #[msgpack(key = "count", default)]
    pub counter: u32,
}

#[derive(ToMessagePack, FromMessagePack)]
pub struct Record<'source> {
    pub label: &'source str,
}
