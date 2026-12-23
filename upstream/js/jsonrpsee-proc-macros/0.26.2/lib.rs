use rpc::core::RpcResult;

#[rpc::proc_macros::rpc(server, client, namespace = "math")]
pub trait Math {
    #[method(name = "sum")]
    async fn sum(&self, left: u32, right: u32) -> RpcResult<u32>;
}

use rpc::core::SubscriptionResult;

#[rpc::proc_macros::rpc(client, server, namespace = "events")]
pub trait Events {
    #[subscription(name = "subscribe", item = String)]
    async fn subscribe(&self, topic: u32) -> SubscriptionResult;
}

pub async fn watch<C: EventsClient>(
    client: &C,
    topic: u32,
) -> Result<rpc::core::client::Subscription<String>, rpc::core::client::Error> {
    EventsClient::subscribe(client, topic).await
}
