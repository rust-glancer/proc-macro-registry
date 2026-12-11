use bm_le::{FromTree, IntoTree, MaxVec};
use typenum::U4;

#[derive(IntoTree, FromTree)]
pub struct Header {
    pub index: u64,
    #[bm(compact)]
    pub payload: MaxVec<u8, U4>,
}

#[derive(IntoTree, FromTree)]
pub enum Packet {
    Empty,
    Index(u64),
}
