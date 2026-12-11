use directed::{NodeId, PortIn, PortOut, Stage, stage};

pub struct Counter;

#[stage(lazy, cache_last, state(Counter))]
pub fn sum(b: u32, a: &u32) -> u32 {
    *a + b
}

pub fn ports(id: NodeId) -> (PortIn<u32>, PortOut<u32>) {
    let handle = sum::handle(id);
    (handle.a(), handle.out())
}
