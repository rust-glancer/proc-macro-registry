use mem_dbg::{DbgFlags, FlatType, MemDbg, MemSize, SizeFlags, True};

#[derive(MemSize, MemDbg)]
#[mem_size(flat)]
pub struct Flags(u8);

#[derive(MemSize, MemDbg)]
#[mem_size(rec)]
pub enum Entry<T> {
    Empty,
    Text(T),
}

pub fn inspect(value: &Entry<String>) -> (usize, core::fmt::Result) {
    (
        value.mem_size(SizeFlags::empty()),
        value.mem_dbg(DbgFlags::empty()),
    )
}

pub fn flat<T: FlatType<Flat = True>>(_: &T) {}

pub fn signatures(value: &Flags) {
    flat(value);
}
