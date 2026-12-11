use derive_more::{From, TryInto};
use quic_rpc_derive::rpc_requests;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Ping;

#[derive(Debug, Deserialize, Serialize)]
pub struct Pong;

#[rpc_requests(Service)]
#[derive(Debug, Deserialize, Serialize, From, TryInto)]
pub enum Request {
    #[rpc(response = Pong)]
    Ping(Ping),
}

#[derive(Debug, Deserialize, Serialize, From, TryInto)]
pub enum Response {
    Pong(Pong),
}

#[derive(Clone, Debug)]
pub struct Service;

impl quic_rpc::Service for Service {
    type Req = Request;
    type Res = Response;
}
