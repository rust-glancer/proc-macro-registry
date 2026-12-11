#![feature(specialization)]

extern crate self as cornflakes;

pub trait DataSize {
    fn data_size(&self) -> usize;
}

pub trait StaticDataSize {
    fn static_data_size() -> usize;
}

use cornflakes_datasize_macro::{DataSize, StaticDataSize};

impl DataSize for String {
    fn data_size(&self) -> usize {
        self.len()
    }
}

impl StaticDataSize for u64 {
    fn static_data_size() -> usize {
        8
    }
}

#[derive(DataSize)]
pub struct Packet {
    pub caption: String,
}

#[derive(StaticDataSize)]
pub struct Header {
    pub id: u64,
}
