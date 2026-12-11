#![allow(deprecated)]

use sp_debug_derive::RuntimeDebug;

#[derive(RuntimeDebug)]
pub struct Named<T> {
    pub item: T,
}

#[derive(RuntimeDebug)]
pub enum Direction {
    Left,
    Right,
}

pub fn debug_named() -> String {
    format!("{:?} {:?}", Named { item: 1usize }, Direction::Left)
}

#[derive(sp_debug_derive::RuntimeDebug)]
pub struct Buffer<T, const N: usize> {
    pub data: [T; N],
}

pub fn debug_buffer(data: [u8; 2]) -> String {
    format!("{:?}", Buffer { data })
}
