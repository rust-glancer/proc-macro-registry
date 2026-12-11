use std::io::{Cursor, Write};

#[impl_enum::as_dyn(Write)]
#[impl_enum::with_methods(pub fn write(&mut self, buf: &[u8]) -> std::io::Result<usize>)]
pub enum Sink {
    Buffer(Vec<u8>),
    Cursor { cursor: Cursor<Vec<u8>>, id: u32 },
}

pub trait T {}
impl T for u8 {}
impl T for u32 {}

#[impl_enum::as_dyn(T)]
pub enum Collection {
    Byte(u8),
    Word(u32),
}
