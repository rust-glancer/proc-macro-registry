use fluvio_protocol::api::Request;
use fluvio_protocol::{Decoder, DecoderVarInt, Encoder, EncoderVarInt, FluvioDefault, RequestApi};

#[derive(Debug, Encoder, Decoder, FluvioDefault)]
pub struct Reply {
    #[varint]
    pub count: i64,
    #[fluvio(min_version = 2, max_version = 4)]
    pub code: u32,
}

#[derive(Debug, Encoder, Decoder, RequestApi, FluvioDefault)]
#[fluvio(
    api_key = 3,
    api_min_version = 1,
    api_max_version = 4,
    response = "Reply"
)]
pub struct Query {
    pub key: u32,
}

fluvio_protocol_derive::fluvio_api! {
    pub struct AnotherQuery {
        pub key: u32,
    }
}

impl Default for AnotherQuery {
    fn default() -> Self {
        Self { key: 0 }
    }
}
