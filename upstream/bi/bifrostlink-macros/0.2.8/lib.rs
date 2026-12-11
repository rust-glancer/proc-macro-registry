use bifrostlink::Config;
use bifrostlink_macros::endpoints;
use serde::{Deserialize, Serialize};

pub struct Server;

#[endpoints(ns = 2)]
impl Server {
    #[endpoints(id = 1, cancel)]
    fn echo(&self, text: String) -> String {
        text
    }
}

pub async fn echo<C: Config>(client: &ServerClient<C>, input: String) -> Result<String, C::Error> {
    client.echo(input).await
}
