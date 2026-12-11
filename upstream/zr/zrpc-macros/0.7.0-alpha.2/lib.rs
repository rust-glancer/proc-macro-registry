use std::{future::Future, pin::Pin};

trait Greeting {
    fn greet(&self, who: String) -> Pin<Box<dyn Future<Output = String> + Send + '_>>;
}

struct Server(String);

#[zrpc_macros::zserver]
impl Greeting for Server {
    async fn greet(&self, who: String) -> String {
        format!("{} {}", self.0, who)
    }
}

use zrpc::zrpcresult::{ZRPCError, ZRPCResult};

#[zrpc_macros::zservice(timeout_s = 1)]
pub trait Numbers {
    async fn count(&self, value: u32) -> u32;
}
