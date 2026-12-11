use perfect_derive::perfect_derive;
use std::sync::Arc;

#[perfect_derive(Clone, Debug)]
pub struct Packet<T: Send> {
    pub payload: Arc<T>,
}

#[perfect_derive(Default)]
pub enum Count<T, U> {
    Other(U),
    #[default]
    Count(T),
}

#[perfect_derive(Default)]
pub struct Ring<T>(Vec<T>);

pub struct NoDerivedTraits;

pub fn clone_packet() -> Packet<NoDerivedTraits> {
    Packet {
        payload: Arc::new(NoDerivedTraits),
    }
    .clone()
}

pub fn default_count() -> Count<u32, NoDerivedTraits> {
    Count::default()
}

pub fn default_ring() -> Ring<NoDerivedTraits> {
    Ring::default()
}
