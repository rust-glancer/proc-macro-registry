use ibc_core_channel_types::acknowledgement::Acknowledgement;
use ibc_core_channel_types::channel::{Counterparty, Order};
use ibc_core_channel_types::error::ChannelError;
use ibc_core_channel_types::packet::Packet;
use ibc_core_channel_types::Version;
use ibc_core_host_types::identifiers::{ChannelId, ConnectionId, PortId};
use ibc_core_router::module::Module;
use ibc_core_router_types::module::ModuleExtras;
use ibc_middleware_module::MiddlewareModule;
use ibc_middleware_module_macros::from_middleware;
use ibc_primitives::Signer;

#[derive(Debug)]
pub struct Stack<M>(pub M);

impl<M: Module> MiddlewareModule for Stack<M> {
    type NextMiddleware = M;

    fn next_middleware(&self) -> &M {
        &self.0
    }

    fn next_middleware_mut(&mut self) -> &mut M {
        &mut self.0
    }
}

from_middleware! {
    impl<M: Module> Module for Stack<M>
}
