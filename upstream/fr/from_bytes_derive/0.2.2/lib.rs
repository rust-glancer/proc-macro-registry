use std::io::{self, Read};

pub trait PackedSize {
    fn packed_size() -> usize;
}

pub trait StructFromBytes {
    fn from_bytes(slice: &[u8], offset: usize) -> io::Result<Box<Self>>;
    fn from_stream<R: Read>(stream: &mut R) -> io::Result<Box<Self>>;
}

#[derive(from_bytes_derive::PackedSize_u8)]
pub struct Code;

#[derive(from_bytes_derive::PackedSize, from_bytes_derive::StructFromBytes)]
pub struct Header {
    pub code: Code,
}

impl Header {
    fn unpack_from_slice(_bytes: &[u8]) -> Result<Self, ()> {
        Ok(Self { code: Code })
    }
}
