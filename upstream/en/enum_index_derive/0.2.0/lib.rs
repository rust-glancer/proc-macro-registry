extern crate enum_index;
#[macro_use]
extern crate enum_index_derive;

use enum_index::{EnumIndex, IndexEnum};

#[derive(EnumIndex, IndexEnum)]
pub enum Message {
    Idle,
    Data(u32),
    Text { code: u8 },
}

pub fn round_trip(message: &Message) -> Option<Message> {
    Message::index_enum(message.enum_index())
}
