#[derive(jppe::ByteEncode, jppe::ByteDecode)]
pub struct Packet {
    pub code: u8,
}

#[derive(jppe::BorrowByteEncode, jppe::BorrowByteDecode)]
pub struct Borrowed {
    pub code: u8,
}
