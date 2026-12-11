#[derive_aliases::derive(Clone, Copy, Debug, Eq, PartialEq, ::core::hash::Hash)]
pub struct Key(u64);

pub fn key(n: u64) -> Key {
    Key(n)
}
