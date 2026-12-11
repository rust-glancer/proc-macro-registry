use jsonrpc_core::{IoHandler, Result};
use jsonrpc_derive::rpc as generate_rpc;

#[generate_rpc(server)]
pub trait Calculator {
    #[rpc(name = "sum")]
    fn sum(&self, x: i32, y: i32) -> Result<i32>;
}

pub struct Server;

impl Calculator for Server {
    fn sum(&self, x: i32, y: i32) -> Result<i32> {
        Ok(x + y)
    }
}

pub fn handler() -> IoHandler {
    let mut handler = IoHandler::new();
    handler.extend_with(Server.to_delegate());
    handler
}
