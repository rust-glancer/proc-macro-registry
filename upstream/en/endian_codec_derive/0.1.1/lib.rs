use endian_codec::{DecodeBE, DecodeLE, DecodeME, EncodeBE, EncodeLE, EncodeME, PackedSize};

#[derive(PackedSize, EncodeLE, EncodeBE, DecodeLE, DecodeBE)]
pub struct Header {
    pub flags: u16,
    pub length: u32,
}

#[derive(PackedSize, EncodeME, DecodeME)]
pub struct Mixed {
    #[endian = "little"]
    pub version: u16,
    #[endian = "big"]
    pub address: u32,
}
