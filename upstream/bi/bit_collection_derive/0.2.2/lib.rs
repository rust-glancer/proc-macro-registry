extern crate bit_collection;

use bit_collection::{BitCollection, BitIter};

#[derive(Copy, Clone)]
#[repr(u8)]
pub enum Flag {
    Ready,
    Busy,
    Third,
    Fourth,
    Fifth,
    Sixth,
    Seventh,
    Eighth,
}

#[derive(Copy, Clone, BitCollection)]
#[bit(Flag)]
pub struct Flags(u8);
