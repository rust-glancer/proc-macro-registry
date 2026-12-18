use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::delegate;

declare_id!("11111111111111111111111111111111");

#[delegate]
#[derive(Accounts)]
pub struct DelegatePlayer<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: The derived addresses are checked by the account constraints.
    #[account(mut, del, seeds = [b"player"], bump)]
    pub player: UncheckedAccount<'info>,
}
