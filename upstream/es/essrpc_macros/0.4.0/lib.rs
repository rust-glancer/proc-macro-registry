use essrpc::RPCError;
use essrpc_macros::essrpc;

#[essrpc]
pub trait Store {
    fn get(&self, id: u32) -> Result<String, RPCError>;
}

#[essrpc(async)]
pub trait Log {
    fn entry(&self, id: u32) -> Result<String, RPCError>;
}
