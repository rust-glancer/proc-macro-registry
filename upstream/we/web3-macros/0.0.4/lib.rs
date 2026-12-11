use web3_macros::{declare_id_with_central_state, BorshSize};

pub trait BorshSize {
    fn borsh_len(&self) -> usize;
}

impl BorshSize for u32 {
    fn borsh_len(&self) -> usize {
        4
    }
}

#[derive(BorshSize)]
pub struct Config {
    pub version: u32,
}

declare_id_with_central_state!("11111111111111111111111111111111");

pub const RECORD_V1: [u8; 32] = web3_macros::compute_hashv!("record");
pub const RECORD_V2: [u8; 32] = web3_macros::compute_record_hash_v2!("record");
