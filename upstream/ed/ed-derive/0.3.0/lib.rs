#![feature(trivial_bounds)]

use ed::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Data<T> {
    pub key: u32,
    pub value: T,
}

#[derive(Encode, Decode)]
pub enum Tagged {
    Entry {
        value: u32,
    },
    #[skip]
    Internal(String),
    Empty,
}

pub fn read_data(bytes: &[u8]) -> ed::Result<Data<u32>> {
    Data::decode(bytes)
}

#[derive(Encode, Decode)]
pub struct Named<T>
where
    T: Clone,
{
    pub value: T,
}

pub fn read_named(bytes: &[u8]) -> ed::Result<Named<u32>> {
    Named::decode(bytes)
}
