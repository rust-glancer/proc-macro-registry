use tokio_codec_macros::{Decode, Encode};
use tokio_util::bytes::{Buf, BytesMut};

#[derive(Encode, Decode)]
pub struct Frame {
    pub tag: u8,
    pub value: u32,
}

#[derive(Encode, Decode)]
pub struct Empty;
