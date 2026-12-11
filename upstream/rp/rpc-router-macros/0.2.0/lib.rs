use rpc_router::{RpcHandlerError, RpcParams, RpcResource};

#[derive(Debug, RpcHandlerError)]
pub enum AppError {
    Invalid,
}

#[derive(Clone, RpcResource)]
pub struct Backend;

#[derive(serde::Deserialize, RpcParams)]
pub struct Request {
    pub id: u64,
}

#[derive(serde::Deserialize, RpcParams)]
pub struct Batch<T, U> {
    pub first: T,
    pub second: U,
}
