use prost::{Enumeration, Message, Oneof};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumeration)]
pub enum Mode {
    Off = 0,
    On = 1,
}

#[derive(Clone, PartialEq, Message)]
pub struct Packet {
    #[prost(string, optional, tag = "1")]
    pub name: Option<String>,
    #[prost(enumeration(Mode), tag = "2")]
    pub mode: i32,
    #[prost(oneof = "Value", tags = "3, 4")]
    pub value: Option<Value>,
}

#[derive(Clone, PartialEq, Oneof)]
pub enum Value {
    #[prost(string, tag = "3")]
    Text(String),
    #[prost(uint32, tag = "4")]
    Count(u32),
}
