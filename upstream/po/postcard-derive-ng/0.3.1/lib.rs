use postcard_schema_ng::Schema;

#[derive(Schema)]
pub struct Packet<T> {
    pub sequence: u16,
    pub data: T,
}

#[derive(Schema)]
pub enum Message {
    Ping,
    Number(u64),
    Packet { sequence: u16, payload: u32 },
}

use postcard_schema_ng as wire;

#[derive(Schema)]
#[postcard(crate = wire)]
pub struct Flag(bool);

pub const MESSAGE_SCHEMA: &'static wire::schema::DataModelType = Message::SCHEMA;
