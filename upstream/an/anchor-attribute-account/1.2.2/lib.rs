use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

pub const SYSTEM_PROGRAM: Pubkey = anchor_lang::pubkey!("11111111111111111111111111111111");

#[account(discriminator = [7])]
pub struct Record {
    pub count: u64,
}

#[zero_copy]
pub struct PackedKey {
    #[accessor(Pubkey)]
    pub bytes: [u8; 32],
}

#[account("external_program")]
pub struct NamespacedRecord {
    pub count: u64,
}

#[account(zero_copy(unsafe), discriminator = [7, 9])]
pub struct LegacyRecord {
    pub count: u64,
}

pub fn explicit_account_types() -> (&'static [u8], &'static [u8]) {
    (
        <NamespacedRecord as anchor_lang::Discriminator>::DISCRIMINATOR,
        <LegacyRecord as anchor_lang::Discriminator>::DISCRIMINATOR,
    )
}
