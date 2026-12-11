use arch_satellite_lang::prelude::*;

#[derive(Accounts)]
pub struct Scope<'info> {
    pub authority: Signer<'info>,
}
