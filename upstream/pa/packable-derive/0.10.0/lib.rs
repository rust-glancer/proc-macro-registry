use packable::{Packable, PackableExt};

#[derive(Packable)]
pub struct Record {
    pub first: u32,
    pub second: u64,
}

#[derive(Packable)]
#[packable(tag_type = u8)]
pub enum Category {
    #[packable(tag = 1)]
    Text,
}

pub fn packed_len(record: &Record) -> usize {
    record.packed_len()
}
