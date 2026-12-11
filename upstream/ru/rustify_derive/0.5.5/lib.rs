use rustify_derive::Endpoint;

#[derive(serde::Deserialize)]
pub struct Reply {
    pub count: u32,
}

#[derive(Endpoint)]
#[endpoint(path = "reply", method = "POST", response = "Reply")]
pub struct Request {}

#[derive(Endpoint)]
#[endpoint(path = "body")]
pub struct BodyRequest {
    #[endpoint(raw)]
    data: Vec<u8>,
}

#[derive(Endpoint)]
#[endpoint(path = "reply", response = "Reply")]
pub struct Query {}
