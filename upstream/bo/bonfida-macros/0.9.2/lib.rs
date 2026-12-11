use bonfida_utils::{BorshSize, InstructionsAccount, WrappedPod, WrappedPodMut};
use solana_program::pubkey::Pubkey;

#[derive(BorshSize)]
pub struct Amount {
    pub values: [u32; 4],
}

#[derive(InstructionsAccount)]
pub struct Accounts<'a, T> {
    #[cons(signer, writable)]
    pub authority: &'a T,
    pub readonly: Option<&'a T>,
}

#[derive(WrappedPod)]
pub struct Data<'a> {
    pub bytes: &'a [u8],
}

#[derive(WrappedPodMut)]
pub struct MutableData<'a> {
    pub bytes: &'a mut [u8],
}

bonfida_utils::declare_id_with_central_state!("11111111111111111111111111111111");

pub const HASH_1: [u8; 32] = bonfida_utils::compute_record_hash!("data");
pub const HASH_2: [u8; 32] = bonfida_utils::compute_record_hash_v2!("data");
