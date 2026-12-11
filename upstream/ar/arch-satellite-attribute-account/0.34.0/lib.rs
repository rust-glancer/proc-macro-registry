use arch_satellite_lang::prelude::*;

declare_id!("0000000000000000000000000000000000000000000000000000000000000000");

pub const KEY: Pubkey = arch_satellite_lang::pubkey!(
    "1111111111111111111111111111111111111111111111111111111111111111"
);

#[account(discriminator = [7])]
pub struct Record {
    pub count: u64,
}

#[zero_copy]
pub struct PackedKey {
    #[accessor(Pubkey)]
    pub bytes: [u8; 32],
}
