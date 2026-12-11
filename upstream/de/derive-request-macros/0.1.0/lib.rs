use derive_request::Request;
use serde::{Deserialize, Serialize};

#[derive(Request)]
#[request(method = "GET", response = String, path = "/health")]
pub struct Health;

#[derive(Serialize)]
pub struct Payload {
    pub name: String,
}

#[derive(Deserialize)]
pub struct Outcome {
    pub id: u32,
}

#[derive(Request)]
#[request(method = "POST", response = Outcome, path = "/items")]
pub struct AddItem {
    #[body]
    pub payload: Payload,
}
