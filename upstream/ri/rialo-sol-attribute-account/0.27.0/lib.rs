use rialo_sol_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

pub const SYSTEM_PROGRAM: Pubkey = rialo_sol_lang::pubkey!("11111111111111111111111111111111");

#[account(discriminator = [7])]
pub struct Record {
    pub count: u64,
}

#[zero_copy]
pub struct PackedKey {
    #[accessor(Pubkey)]
    pub bytes: [u8; 32],
}
