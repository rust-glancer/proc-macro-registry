use byteserde::prelude::{
    ByteDeserializeBytes, ByteDeserializeSlice, ByteSerializeHeap, ByteSerializeStack,
};
use byteserde::size::{ByteSerializedLenOf, ByteSerializedSizeOf};

#[derive(
    byteserde_derive::ByteSerializeStack,
    byteserde_derive::ByteSerializeHeap,
    byteserde_derive::ByteDeserializeSlice,
    byteserde_derive::ByteDeserializeBytes,
    byteserde_derive::ByteSerializedSizeOf,
    byteserde_derive::ByteSerializedLenOf,
)]
#[byteserde(endian = "be")]
pub struct Header {
    pub id: u16,
    pub flags: u8,
}

const HEADER_MARKER: &[u8] = &[0];

#[derive(byteserde_derive::ByteDeserializeSlice, byteserde_derive::ByteDeserializeBytes)]
#[byteserde(peek(0, 1))]
pub enum Frame {
    #[byteserde(eq(HEADER_MARKER))]
    Header(Header),
}

pub fn supports_frame_parsing<T>()
where
    T: ByteDeserializeSlice<T> + ByteDeserializeBytes<T>,
{
}

pub fn frame_parsing() {
    supports_frame_parsing::<Frame>();
}

pub fn encoded_lengths(header: &Header) -> (usize, usize) {
    (Header::byte_size(), header.byte_len())
}

pub fn has_wire_traits<T>()
where
    T: ByteSerializeStack + ByteSerializeHeap + ByteDeserializeSlice<T> + ByteDeserializeBytes<T>,
{
}

pub fn header_wire_traits() {
    has_wire_traits::<Header>();
}
