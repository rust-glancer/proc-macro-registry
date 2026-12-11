use karyon_jsonrpc::{error::RPCError, server::channel::Channel};
use karyon_jsonrpc_macro::{rpc_impl, rpc_method, rpc_pubsub_impl};
use serde_json::Value;
use std::sync::Arc;

pub struct Files;

#[rpc_impl(name = "files")]
impl Files {
    #[rpc_method(name = "file.read")]
    async fn read(&self, params: Value) -> Result<Value, RPCError> {
        Ok(params)
    }
}

#[rpc_pubsub_impl]
impl Files {
    async fn watch(
        &self,
        _channel: Arc<Channel>,
        _method: String,
        params: Value,
    ) -> Result<Value, RPCError> {
        Ok(params)
    }
}
