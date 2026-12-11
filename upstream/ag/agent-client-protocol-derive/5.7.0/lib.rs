use agent_client_protocol as rpc;
use rpc::{JsonRpcMessage, JsonRpcNotification, JsonRpcRequest, JsonRpcResponse};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonRpcResponse)]
#[response(crate = rpc)]
pub struct Greeting<T> {
    greeting: T,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonRpcRequest)]
#[request(response = Greeting<String>, crate = rpc)]
#[request(method = "_example/hello")]
pub struct Hello {
    name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonRpcNotification)]
#[notification(method = "_example/ping")]
pub struct Ping {
    sequence: u64,
}

pub fn message_names(hello: &Hello, ping: &Ping) -> (String, String) {
    (hello.method().to_owned(), ping.method().to_owned())
}

pub fn greeting() -> <Hello as JsonRpcRequest>::Response {
    Greeting {
        greeting: String::from("hello"),
    }
}
