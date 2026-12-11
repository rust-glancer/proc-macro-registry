extern crate self as kf_protocol;

use kf_protocol_api::Request;
pub use kf_protocol_core::{bytes, Decoder, Encoder, Version};
use kf_protocol_derive::{Decode, Encode, KfDefault, RequestApi};

#[derive(Decode, Encode, KfDefault)]
pub struct Record {
    pub count: u8,
    #[fluvio_kf(min_version = 1, max_version = 5)]
    pub optional: u16,
}

#[derive(Decode, Encode, KfDefault)]
pub struct Response {
    pub ok: u8,
}

#[derive(Decode, Encode, KfDefault, RequestApi)]
#[fluvio_kf(
    api_key = 2,
    api_min_version = 1,
    api_max_version = 5,
    response = "Response"
)]
pub struct Metadata {
    pub version: u8,
}
