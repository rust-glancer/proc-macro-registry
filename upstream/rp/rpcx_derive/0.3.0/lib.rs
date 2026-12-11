use serde::{Deserialize, Serialize};
use std::{
    error::Error as _,
    io::{Error, ErrorKind, Result},
};

pub enum SerializeType {
    JSON,
    MsgPack,
    Raw,
}

pub trait RpcxParam {
    fn into_bytes(&self, st: SerializeType) -> Result<Vec<u8>>;
    fn from_slice(&mut self, st: SerializeType, data: &[u8]) -> Result<()>;
}

#[derive(rpcx_derive::RpcxParam, Serialize, Deserialize)]
pub struct Request {
    pub account: u32,
}
