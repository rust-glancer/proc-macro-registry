#![allow(dead_code)]

use quickcheck::Arbitrary;

#[derive(Clone, quickcheck_derive::Arbitrary)]
pub struct Entry {
    name: String,
    count: u32,
}

#[derive(Clone, quickcheck_derive::Arbitrary)]
enum Flag {
    Up,
    Down,
}

pub fn sample<G: quickcheck::Gen>(generator: &mut G) -> Entry {
    Entry::arbitrary(generator)
}

#[derive(Clone, quickcheck_derive::Arbitrary)]
pub struct Pair<T>(u8, T)
where
    T: Clone;
