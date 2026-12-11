use asyncapi_rust::{AsyncApi, ToAsyncApiMessage};
use schemars::JsonSchema;

#[derive(JsonSchema, ToAsyncApiMessage)]
#[asyncapi(summary = "Sample message")]
pub struct Sample {
    pub count: u32,
}

#[derive(AsyncApi)]
#[asyncapi(title = "Sample API", version = "1.0.0")]
#[asyncapi_messages(Sample)]
pub struct SampleApi;

pub fn spec() -> asyncapi_rust::AsyncApiSpec {
    SampleApi::asyncapi_spec()
}
