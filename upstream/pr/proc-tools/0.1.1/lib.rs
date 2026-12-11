use proc_tools::{ByteEncode, New, concat_vars};

#[derive(ByteEncode, New)]
pub struct Record {
    pub value: u16,
    pub checksum: [u8; 2],
}

pub fn show(word: String, count: u32) -> String {
    concat_vars!(word: String, count: u32)
}
