use cmp_by_derive::{CmpBy, HashBy};
use std::hash::{Hash, Hasher};

#[derive(CmpBy, HashBy)]
#[cmp_by(priority())]
#[hash_by(priority())]
pub struct Entry {
    #[cmp_by]
    #[hash_by]
    pub id: u32,
    pub weight: u16,
}

impl Entry {
    fn priority(&self) -> u16 {
        self.weight
    }
}

#[derive(CmpBy, HashBy)]
pub struct Pair(
    pub f32,
    #[cmp_by]
    #[hash_by]
    pub u64,
);

pub fn equivalent(left: &Pair, right: &Pair) -> bool {
    left == right
}

pub fn hash_entry(entry: &Entry, state: &mut impl Hasher) {
    entry.hash(state);
}
