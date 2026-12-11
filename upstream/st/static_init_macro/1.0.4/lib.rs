use static_init::{constructor, dynamic};

#[dynamic(lazy)]
pub static ITEMS: Vec<u32> = vec![1, 2];

#[dynamic]
static mut LOCKED: Vec<u32> = Vec::new();

#[constructor(0)]
extern "C" fn setup() {}

#[static_init_macro::destructor]
extern "C" fn cleanup() {}

pub fn size() -> usize {
    ITEMS.len() + LOCKED.read().len()
}
