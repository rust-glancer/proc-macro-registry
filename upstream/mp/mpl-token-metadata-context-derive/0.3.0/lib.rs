use mpl_token_metadata_context_derive::AccountContext;
use solana_program::{instruction::AccountMeta, pubkey::Pubkey};

pub static ID: Pubkey = Pubkey::new_from_array([1; 32]);

pub struct Context<T> {
    pub accounts: T,
}

pub struct ValidateArgs;

#[derive(AccountContext)]
pub enum Instruction {
    /// Store the RuleSet.
    #[account(name = "payer", signer, writable, desc = "The payer")]
    #[account(1, writable, name = "rule_set_pda", desc = "The rule set")]
    Store,
    /// Validate using extra accounts.
    #[account(0, name = "mint", desc = "The mint")]
    #[account(1, optional, signer, writable, name = "rule_authority")]
    #[args(additional_rule_accounts: Vec<AccountMeta>)]
    Validate(ValidateArgs),
}

pub fn make_instruction(payer: Pubkey, rule_set_pda: Pubkey) -> Box<builders::Store> {
    builders::StoreBuilder::new()
        .payer(payer)
        .rule_set_pda(rule_set_pda)
        .build()
        .expect("store inputs are present")
}
