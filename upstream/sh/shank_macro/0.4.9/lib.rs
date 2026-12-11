use borsh::BorshSerialize;
use shank::{ShankAccount, ShankBuilder, ShankContext, ShankInstruction, ShankType};
use solana_program::pubkey::Pubkey;

pub const ID: Pubkey = Pubkey::new_from_array([4; 32]);

#[derive(ShankType)]
#[pod_sentinel(255)]
pub struct Counter {
    pub value: u8,
}

#[derive(ShankAccount)]
#[seeds("root", program_id, owner("metadata owner"), id("small index", u8))]
pub struct Metadata {
    #[idl_type("Counter")]
    pub counter: u8,
}

#[derive(BorshSerialize, ShankBuilder, ShankContext, ShankInstruction)]
pub enum Instruction {
    #[account(0, name = "owner", signer)]
    #[account(1, name = "payer", optional)]
    Create,
}

pub fn create_builder() -> Box<builders::CreateBuilder> {
    builders::CreateBuilder::new()
}

pub fn account_address(program_id: &Pubkey, owner: &Pubkey) -> (Pubkey, u8) {
    Metadata::shank_pda(program_id, owner, 3)
}
