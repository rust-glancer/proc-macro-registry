use mpl_token_metadata_context_derive::AccountContext;
use solana_program::account_info::AccountInfo;

pub struct Context<'a, T> {
    pub accounts: T,
    pub remaining_accounts: Vec<&'a AccountInfo<'a>>,
}

pub struct Input;

#[derive(AccountContext)]
pub enum Instruction {
    #[account(name = "payer")]
    #[args(amount: u64)]
    #[args(bytes: Vec<u8>)]
    Mint(Input),
}

pub fn mint(
    payer: solana_program::pubkey::Pubkey,
) -> Result<Box<builders::Mint>, Box<dyn std::error::Error>> {
    builders::MintBuilder::new()
        .payer(payer)
        .amount(1)
        .bytes(vec![1, 2])
        .build(Input)
}
