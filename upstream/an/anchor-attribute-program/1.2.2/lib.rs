use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod demo {
    use super::*;

    #[instruction(discriminator = [7])]
    pub fn ping(_context: Context<Ping>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Ping {}
