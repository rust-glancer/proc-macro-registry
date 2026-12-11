use serde::{Deserialize, Serialize};

#[jacquard_macros::id_type]
pub struct JobId(u64);

#[jacquard_macros::bounded_value(max = 40)]
pub struct ChunkSize(u8);

#[jacquard_macros::must_use_handle]
pub struct Lease;

#[jacquard_macros::public_model]
pub struct Request {
    pub name: String,
}

pub const JOB: u64 = JobId::new(7).get();
pub const MAX: u8 = ChunkSize::MAX;
