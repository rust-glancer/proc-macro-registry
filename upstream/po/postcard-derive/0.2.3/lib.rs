use postcard::experimental::max_size::MaxSize;
use postcard_schema as schema;
use postcard_schema::{Schema, Schema as Describe};

#[derive(MaxSize)]
pub struct Message {
    pub code: u8,
}

#[derive(MaxSize, Describe)]
#[postcard(crate = crate::schema)]
#[serde(rename = "Wire")]
pub enum WireMessage {
    #[serde(rename = "E")]
    Empty,
    Code {
        #[serde(rename = "status")]
        code: u8,
    },
}

#[derive(Describe)]
#[postcard(bound = "")]
pub struct CustomBound<T: Schema>(pub T);

pub const HEADER_SIZE: usize = Message::POSTCARD_MAX_SIZE;
pub const WIRE_SIZE: usize = WireMessage::POSTCARD_MAX_SIZE;
pub const WIRE_SCHEMA: &schema::schema::NamedType = WireMessage::SCHEMA;
pub const CUSTOM_SCHEMA: &schema::schema::NamedType = CustomBound::<u8>::SCHEMA;

#[derive(MaxSize, Describe)]
#[postcard(crate = crate::schema)]
pub struct Pair<T, U>(pub T, pub U)
where
    T: Copy;

pub const PAIR_SIZE: usize = Pair::<u8, u16>::POSTCARD_MAX_SIZE;
pub const PAIR_SCHEMA: &schema::schema::NamedType = Pair::<u8, u16>::SCHEMA;
