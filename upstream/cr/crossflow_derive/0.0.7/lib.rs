use crossflow::{DeliveryLabel, Stream, StreamPack};

#[derive(StreamPack)]
pub struct Events {
    pub value: u8,
}

#[derive(Stream)]
pub struct Event(pub u8);

#[derive(Debug, Eq, Hash, PartialEq, DeliveryLabel)]
pub enum Label {
    Open,
    Closed,
}

#[derive(crossflow::Joined)]
pub struct Data {
    pub value: u8,
}
