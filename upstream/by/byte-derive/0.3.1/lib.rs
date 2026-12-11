use byte::{TryRead, TryWrite};

#[derive(byte_derive::TryRead, byte_derive::TryWrite)]
pub struct Header {
    pub code: u16,
    pub count: u8,
}

pub fn read(bytes: &[u8]) -> byte::Result<(Header, usize)> {
    Header::try_read(bytes, byte::LE)
}

pub fn write(value: &Header, bytes: &mut [u8]) -> byte::Result<usize> {
    value.try_write(bytes, byte::LE)
}
