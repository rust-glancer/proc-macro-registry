use rialo_sol_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[rialo_sol_attribute_program::program]
pub mod counter {
    use super::*;

    #[instruction(discriminator = [7])]
    pub fn ping(_context: Context<Ping>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Ping {}
