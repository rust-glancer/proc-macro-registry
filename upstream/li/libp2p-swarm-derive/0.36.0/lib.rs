pub type Event = core::convert::Infallible;

#[derive(libp2p_swarm::NetworkBehaviour)]
#[behaviour(to_swarm = "Event", prelude = "libp2p_swarm::derive_prelude")]
pub struct Behaviour {
    first: libp2p_swarm::dummy::Behaviour,
    second: libp2p_swarm::dummy::Behaviour,
}

pub fn require_impl<T: libp2p_swarm::NetworkBehaviour<ToSwarm = Event>>() {}

pub fn check() {
    require_impl::<Behaviour>();
}
