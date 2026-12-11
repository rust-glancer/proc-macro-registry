use ractor::RpcReplyPort;
use ractor_cluster::{RactorClusterMessage, RactorMessage};

#[derive(RactorMessage)]
pub struct Local<T>(pub T)
where
    T: Send + 'static;

#[derive(RactorClusterMessage)]
pub enum Network {
    Tick,
    Log(String),
    #[rpc]
    Get {
        key: String,
        reply: RpcReplyPort<String>,
    },
}

pub fn serializable<M: ractor::Message>() -> bool {
    M::serializable()
}
