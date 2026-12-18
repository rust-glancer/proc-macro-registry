use bytemuck::{AnyBitPattern, ByteEq, ByteHash, Pod, Zeroable};

#[derive(Clone, Copy, Zeroable, Pod, ByteEq, ByteHash)]
#[repr(C)]
pub struct Word(pub u32);

#[derive(Clone, Copy, AnyBitPattern)]
pub struct Point {
    pub x: u32,
    pub y: u32,
}

pub fn make_point() -> Point {
    Point::zeroed()
}

fn needs_word<T: Pod + Eq + core::hash::Hash>() {}

const _: fn() = needs_word::<Word>;
