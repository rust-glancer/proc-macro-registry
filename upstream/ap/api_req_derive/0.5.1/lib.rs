#[derive(serde::Serialize, api_req_derive::Payload)]
#[api_req(method = api_req::Method::GET, path = "/examples/{id}")]
pub struct Request {
    pub id: u32,
}

#[derive(api_req_derive::ApiCaller)]
#[api_req(base_url = "https://example.invalid")]
pub struct Client;
