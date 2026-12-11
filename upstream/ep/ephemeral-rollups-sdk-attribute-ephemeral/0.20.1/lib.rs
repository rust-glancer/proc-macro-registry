use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::ephemeral;

declare_id!("11111111111111111111111111111111");

#[ephemeral]
pub mod program {
    use super::*;

    pub fn ping() -> u8 {
        7
    }
}

pub fn buffer<'info>(accounts: &program::InitializeAfterUndelegation<'info>) -> Pubkey {
    accounts.buffer.key()
}
