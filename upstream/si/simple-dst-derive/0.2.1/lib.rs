use simple_dst::{CloneToUninit, Dst, ToOwned};

#[derive(Dst, CloneToUninit, ToOwned)]
#[repr(transparent)]
pub struct Packet {
    pub payload: [u8],
}
