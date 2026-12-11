#[jsonrpc_client::api]
pub trait Math {
    async fn double(&self, x: u64) -> u64;
    async fn ping(&self);
}

#[jsonrpc_client::implement(Math)]
pub struct Client {
    #[jsonrpc_client(inner)]
    sender: reqwest::Client,
    #[jsonrpc_client(base_url)]
    source: String,
}
