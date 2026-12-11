use rialo_sol_lang::prelude::*;

const ID: Pubkey = Pubkey::new_from_array([1; 32]);

#[event(discriminator = [1, 2])]
pub struct Paid {
    pub amount: u64,
}

#[event_cpi]
#[derive(Accounts)]
pub struct Send<'info> {
    pub signer: Signer<'info>,
}

pub fn log(amount: u64) {
    emit!(Paid { amount });
}

pub fn log_cpi(ctx: Context<Send>, amount: u64) -> Result<()> {
    emit_cpi!(Paid { amount });
    Ok(())
}
