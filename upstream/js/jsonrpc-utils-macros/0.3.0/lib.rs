use jsonrpc_utils::{BlockingHttpClient, HttpClient};
use jsonrpc_utils_macros::rpc_client;

pub struct Client {
    inner: HttpClient,
}

#[rpc_client]
impl Client {
    #[rpc(name = "lookup.v2")]
    pub async fn lookup(&self, id: u32) -> anyhow::Result<String>;
}

pub struct BlockingClient {
    inner: BlockingHttpClient,
}

#[rpc_client]
impl BlockingClient {
    pub fn count(&self) -> anyhow::Result<usize>;
}
