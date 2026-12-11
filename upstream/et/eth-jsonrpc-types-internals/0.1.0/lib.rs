use serde::{Deserialize, Serialize};

pub trait JsonRpcRequest {
    type Response;

    fn required_len() -> usize;
    fn valid_len() -> usize;
    fn method_name(&self) -> &'static str;
    fn value_vec(self) -> Vec<serde_json::Value>;
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct OneItemTupleTrick;

pub struct Reply;

eth_jsonrpc_types_internals::construct_params!(FindParams: [u64], Reply);

pub const NAME: &str = eth_jsonrpc_types_internals::construct_rpcname!(FindParams);
