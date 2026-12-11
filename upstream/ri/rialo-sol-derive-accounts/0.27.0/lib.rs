use rialo_sol_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[derive(Accounts)]
pub struct Scope<'info> {
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(nonce: u64)]
pub struct UsePda<'info> {
    pub scope: Scope<'info>,
    #[account(seeds = [b"required", &nonce.to_le_bytes()], bump)]
    pub pda: UncheckedAccount<'info>,
    #[account(seeds = [b"optional"], bump)]
    pub optional_pda: Option<UncheckedAccount<'info>>,
}

pub fn bump(ctx: Context<UsePda<'_>>) -> u8 {
    ctx.bumps.pda
}
