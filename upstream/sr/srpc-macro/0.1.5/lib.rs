use srpc_macro::{rpc, top_route};

#[rpc]
pub struct Service {
    pub value: u64,
}

pub fn peer() -> Option<<Service as srpc::Peer>::Struct> {
    None::<ServicePeer>
}

pub fn top(__srpc_inner_ctx: u32) -> u32 {
    top_route!()
}
