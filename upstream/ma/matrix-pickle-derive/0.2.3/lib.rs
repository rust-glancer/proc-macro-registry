use matrix_pickle::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Record<T: Decode> {
    count: u32,
    payload: T,
    #[secret]
    key: Box<[u8; 16]>,
}

#[derive(Encode, Decode)]
pub struct Bytes([u8; 32]);

pub fn encoding<T: Encode + Decode>(_: &T) {}

pub fn check(record: &Record<u32>, bytes: &Bytes) {
    encoding(record);
    encoding(bytes);
}

#[derive(Encode, Decode)]
pub struct Pair(u32, u32);
