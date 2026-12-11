use ask_nicely::prelude::gen_client;

#[gen_client("https://example.invalid")]
pub struct Api;

#[derive(serde::Serialize, nicely_macros::Request)]
#[request(response = Message, method = "get", path = "/hello", get_data = None, authed)]
pub struct Read;

#[derive(serde::Deserialize)]
pub struct Message {
    pub text: String,
}
