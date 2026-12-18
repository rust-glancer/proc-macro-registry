use arbitrary::{Arbitrary as Generate, Result, Unstructured};
use std::marker::PhantomData;

pub const HEADER: u8 = 5;

pub fn pick(input: &mut Unstructured<'_>) -> Result<u32> {
    input.arbitrary()
}

#[derive(arbitrary::Arbitrary)]
pub struct Packet<'s, T> {
    pub name: &'s str,
    pub item: T,
    #[arbitrary(with = crate::pick)]
    pub score: u32,
    #[arbitrary(value = crate::HEADER)]
    pub tag: u8,
    #[arbitrary(default)]
    pub cache: Vec<String>,
}

#[derive(Generate)]
#[arbitrary(bound = "")]
pub struct Tag<T>(#[arbitrary(default)] pub PhantomData<T>);

pub struct HasNoGenerator;

#[derive(Generate)]
pub enum Choice {
    Selectable,
    #[arbitrary(skip)]
    Hidden,
}

fn choose<T: for<'a> Generate<'a>>() {}
const _: fn() = choose::<Tag<HasNoGenerator>>;

pub fn packet_from_bytes(input: &[u8]) -> Result<Packet<'_, u16>> {
    Packet::arbitrary(&mut Unstructured::new(input))
}

#[derive(Generate)]
pub struct Pair<A, B>(pub A, pub B);

#[derive(Generate)]
pub struct Array<T, const N: usize>(pub [T; N]);

pub fn recursive_hints()
-> core::result::Result<(usize, Option<usize>), arbitrary::MaxRecursionReached> {
    Pair::<u32, u64>::try_size_hint(0)
}
