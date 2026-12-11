use solana_program::pubkey::Pubkey;
use swig_shank_macro::ShankAccount;

#[derive(ShankAccount)]
#[seeds("example")]
pub struct Account {
    pub count: u8,
}

pub fn seeds() -> [&'static [u8]; 1] {
    Account::shank_seeds()
}

pub fn address(program: &Pubkey) -> (Pubkey, u8) {
    Account::shank_pda(program)
}
