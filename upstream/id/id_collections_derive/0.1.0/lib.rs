use id_collections::{id_type, Id};

#[id_type]
pub struct NodeId(u32);

#[id_type(debug = "standard", serde = true)]
pub struct EdgeId {
    pub raw: u64,
}

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Debug, Id)]
pub struct RawId(u32);

pub fn round_trip(index: u32) -> u32 {
    NodeId::from_index(index).to_index()
}
