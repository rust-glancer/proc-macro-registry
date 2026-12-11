use ringkernel_derive::{ControlBlockState, GpuType, PersistentMessage, RingMessage};
use rkyv::{Archive, Deserialize, Serialize};

#[repr(C)]
#[derive(Clone, Copy, Archive, Deserialize, Serialize, RingMessage, PersistentMessage, GpuType)]
#[message(type_id = 9)]
#[persistent_message(handler_id = 4, requires_response = true)]
pub struct Packet {
    pub code: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, ControlBlockState)]
#[state(version = 2)]
pub struct Progress {
    pub count: u32,
}

pub fn state_version() -> u32 {
    use ringkernel_core::state::EmbeddedState;
    Progress::VERSION
}
