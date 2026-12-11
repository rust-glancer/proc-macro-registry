use cord::Cord;

#[derive(Cord)]
pub struct Packet {
    #[cord(width = 16)]
    pub data: Vec<u8>,
    #[cord(varint)]
    pub sequence: u32,
    pub enabled: bool,
}

#[derive(Cord)]
pub enum Event {
    #[cord(index = 1)]
    Begin,
    #[cord(index = 9)]
    Entry(u32),
}

pub fn requires_serde<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}

pub fn check() {
    requires_serde::<Packet>();
    requires_serde::<Event>();
}
