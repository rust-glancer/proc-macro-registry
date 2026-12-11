use proc_util_macros::{overwrite_with, suppress_item};

#[suppress_item]
fn removed() -> usize {
    missing()
}

#[overwrite_with {
    pub struct Replacement(pub u32);
    pub fn make() -> Replacement { Replacement(7) }
}]
struct Original;

#[overwrite_with]
struct Removed;

pub fn use_replacement() -> u32 {
    make().0
}
