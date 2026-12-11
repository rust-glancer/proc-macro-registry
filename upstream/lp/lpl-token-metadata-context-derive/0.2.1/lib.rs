use safecoin_program::{account_info::AccountInfo, pubkey::Pubkey};

pub struct Context<'a, T> {
    pub accounts: T,
    pub remaining_accounts: Vec<&'a AccountInfo<'a>>,
}

#[derive(lpl_token_metadata_context_derive::AccountContext)]
pub enum Instruction {
    #[account(0, writable, signer, name = "payer", desc = "Funds the instruction")]
    Send,
}

pub fn send(payer: Pubkey) -> Result<Box<builders::Send>, Box<dyn std::error::Error>> {
    builders::SendBuilder::new().payer(payer).build()
}
