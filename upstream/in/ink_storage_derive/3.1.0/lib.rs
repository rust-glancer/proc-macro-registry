use ink_primitives::{Key, KeyPtr};
use ink_storage::traits::{PackedLayout, SpreadAllocate, SpreadLayout, StorageLayout};

#[derive(
    scale::Encode, scale::Decode, PackedLayout, SpreadAllocate, SpreadLayout, StorageLayout,
)]
pub struct Record {
    pub amount: u32,
    pub flag: bool,
}

#[derive(SpreadAllocate, SpreadLayout)]
pub struct Pair(pub u32, pub bool);

#[derive(SpreadLayout, StorageLayout)]
pub enum Choice {
    First(u32),
    Second { flag: bool },
}

pub const FOOTPRINT: u64 = Record::FOOTPRINT;

pub fn layout(key: Key) -> ink_metadata::layout::Layout {
    Record::layout(&mut KeyPtr::from(key))
}

pub fn allocation(key: Key) -> Pair {
    Pair::allocate_spread(&mut KeyPtr::from(key))
}
