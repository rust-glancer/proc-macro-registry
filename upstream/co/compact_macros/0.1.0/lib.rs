extern crate compact;
#[macro_use]
extern crate compact_macros;

#[derive(Clone, Compact)]
pub struct Record {
    pub id: u32,
}

#[derive(Clone, Compact)]
pub enum Entry {
    Empty,
    Id(u32),
}

pub fn uses_compact(value: &Record) -> usize {
    compact::Compact::dynamic_size_bytes(value)
}
