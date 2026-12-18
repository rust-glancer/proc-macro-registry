extern crate self as knet;

use derive_knet::DeriveKnet;

pub trait KnetTransform: Sized {
    fn serialize(&self) -> Vec<u8>;
    fn deserialize(&mut self, bytes: &[u8]);
    fn from_raw(bytes: &[u8]) -> Self;
    fn get_size_of_data(bytes: &[u8]) -> usize;
    fn get_size_of_payload() -> usize;
}

#[derive(DeriveKnet)]
pub enum Query {
    Ping(u8),
    Inform(u8),
}
