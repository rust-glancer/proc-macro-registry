use chia_streamable_macro::{Streamable, streamable};

#[derive(Streamable)]
pub struct Header {
    pub index: u32,
    pub flag: bool,
}

#[streamable]
pub struct Request {
    index: u32,
}

#[streamable(no_streamable)]
pub struct Empty {}

pub fn request(index: u32) -> Request {
    Request::new(index)
}
