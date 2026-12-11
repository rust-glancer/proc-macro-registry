use jsonrpsee::core::RpcResult;

#[jsonrpsee::proc_macros::rpc(server, client, namespace = "math")]
pub trait Math {
    #[method(name = "sum")]
    async fn sum(&self, left: u32, right: u32) -> RpcResult<u32>;
}

use jsonrpsee::core::SubscriptionResult;

#[jsonrpsee::proc_macros::rpc(client, server, namespace = "events")]
pub trait Events {
    #[subscription(name = "subscribe", item = String)]
    async fn subscribe(&self, topic: u32) -> SubscriptionResult;
}

pub async fn watch<C: EventsClient>(
    client: &C,
    topic: u32,
) -> Result<jsonrpsee::core::client::Subscription<String>, jsonrpsee::core::client::Error> {
    EventsClient::subscribe(client, topic).await
}
