#![allow(dead_code)]

#[derive(rand_derive::Rand)]
pub struct Pair {
    first: u8,
    second: u16,
}

pub fn arbitrary(rng: &mut impl rand::Rng) -> Pair {
    rng.gen()
}

#[derive(rand_derive::Rand)]
pub struct Reading(u8, u16);

#[derive(rand_derive::Rand)]
pub struct Token;

pub fn arbitrary_tuple_and_unit(rng: &mut impl rand::Rng) -> (Reading, Token) {
    (rng.gen(), rng.gen())
}
