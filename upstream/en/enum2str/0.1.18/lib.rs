extern crate alloc;

use enum2str::EnumStr;

#[derive(EnumStr)]
pub enum Color {
    Red,
    #[enum2str("deep blue")]
    Blue,
}

#[derive(EnumStr)]
pub enum Answer {
    #[enum2str("value {} is {}")]
    Pair(u32, bool),
    #[enum2str("Value: {value}")]
    Named { value: u32 },
}
