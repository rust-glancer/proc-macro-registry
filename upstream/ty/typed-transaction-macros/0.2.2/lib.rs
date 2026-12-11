use anchor_lang::prelude::{AccountDeserialize, AccountSerialize, ProgramError, Pubkey, Result};
use anchor_lang::solana_program::instruction::AccountMeta;
use anchor_lang::{Discriminator, Owner};
use borsh::BorshDeserialize;
use typed_transaction_macros::{typed_instruction, FromSignedTransaction, TypedAccounts};

pub trait FromAccountMetas: Sized {
    fn from_account_metas(account_metas: &[AccountMeta]) -> Result<Self>;
}

pub trait VariableDiscriminator {
    const DISCRIMINATOR: &'static [u8];
}

pub trait InstructionOwner {
    fn check_owner(pubkey: &Pubkey) -> Result<()>;
}

pub trait DeserializeWithDiscriminator: Sized {
    fn try_deserialize(bytes: &[u8]) -> Result<Self>;
}

pub trait TypedInstruction: Sized {
    fn try_from(raw: &[u8]) -> Result<Self>;
}

#[derive(TypedAccounts)]
pub struct Access {
    #[account(mut, signer)]
    pub authority: AccountMeta,
    pub destination: AccountMeta,
}

const AUTHORITY: Pubkey = anchor_lang::solana_program::system_program::ID;

#[typed_instruction(discriminator = [4, 7], owner = AUTHORITY)]
pub struct SetCount {
    pub count: u32,
}

impl TypedInstruction for SetCount {
    fn try_from(raw: &[u8]) -> Result<Self> {
        Self::try_deserialize(raw)
    }
}

pub struct SignedTransaction {
    pub header: (),
    pub recent_blockhash: [u8; 32],
    pub instructions: Vec<Vec<u8>>,
}

impl SignedTransaction {
    pub fn try_deserialize_transaction(_: &[u8]) -> Result<Self> {
        Err(ProgramError::InvalidInstructionData.into())
    }
}

#[derive(FromSignedTransaction)]
pub struct Transaction {
    pub header: (),
    pub recent_blockhash: [u8; 32],
    pub set_count: SetCount,
}

pub fn parse(accounts: &[AccountMeta]) -> Result<Access> {
    Access::from_account_metas(accounts)
}
