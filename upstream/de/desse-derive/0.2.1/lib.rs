use desse::{Desse, DesseSized};

#[derive(Desse, DesseSized)]
pub struct Record(pub u32, pub u16);

#[derive(Desse, DesseSized)]
pub enum Frame {
    Empty,
    Value(u16),
    Pair { id: u32, flags: u8 },
}

pub fn record_bytes(record: &Record) -> [u8; Record::SIZE] {
    record.serialize()
}

pub fn frame(bytes: &[u8; Frame::SIZE]) -> Frame {
    Frame::deserialize_from(bytes)
}
