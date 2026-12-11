#[derive(Debug)]
pub struct Item(pub u32);

#[derive(derive_flat_debug::DebugFlat)]
pub enum Entry {
    Unit,
    Pair(String, u32),
    Item(Item),
    Named { value: usize },
    Unknown(#[debug(skip)] u32),
}
