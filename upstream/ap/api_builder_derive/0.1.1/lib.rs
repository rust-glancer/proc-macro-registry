use api_builder::{
    Endpoint, ReqwestAsyncClient, ReqwestClient, RestClient, api_endpoint, api_rest_client,
};

type APIError = std::io::Error;

#[derive(ReqwestClient, ReqwestAsyncClient)]
pub struct Client {
    client: reqwest::blocking::Client,
    async_client: reqwest::Client,
}

#[api_rest_client(error = APIError, base = "\"https://example.com/v1/\"")]
impl RestClient for Client {}

#[derive(serde::Serialize)]
pub struct Payload {
    id: String,
}

#[api_endpoint(method = GET, path = "\"ab\"", self_as_body = "application/json")]
impl Endpoint for Payload {}
