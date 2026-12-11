use ruff_index::newtype_index;

#[newtype_index]
#[derive(Ord, PartialOrd)]
pub struct BlockIndex;
