use hash32::{FnvHasher, Hash, Hasher};
use hash32_derive::Hash32;

#[derive(Hash32)]
pub struct Record<T> {
    pub serial: u16,
    pub item: T,
}

#[derive(Hash32)]
pub struct Pair(u16, u8);

pub fn hash(record: &Record<u8>, pair: &Pair) -> u32 {
    let mut hasher = FnvHasher::default();
    record.hash(&mut hasher);
    pair.hash(&mut hasher);
    hasher.finish()
}
