#![cfg(test)]

use anchor_lang::prelude::*;

const ID: Pubkey = Pubkey::new_from_array([1; 32]);
const EVENT_AUTHORITY_AND_BUMP: (Pubkey, u8) = (Pubkey::new_from_array([2; 32]), 7);
const PAID_DISCRIMINATOR: &[u8] = b"paid";

#[event(discriminator = PAID_DISCRIMINATOR)]
pub struct Paid {
    amount: u64,
}

#[event]
pub struct DefaultDiscriminator;

#[event_cpi]
#[derive(Accounts)]
pub struct Send<'info> {
    pub signer: Signer<'info>,
}

struct CpiContext<'info> {
    accounts: Send<'info>,
}

#[allow(dead_code)]
fn log_payment(amount: u64) {
    let _: () = emit!(Paid { amount });
}

#[allow(dead_code)]
fn log_payment_cpi(ctx: CpiContext<'_>, amount: u64) -> Result<()> {
    let _: () = emit_cpi!(Paid { amount });
    Ok(())
}

#[allow(dead_code)]
fn cpi_accounts<'a, 'info>(
    accounts: &'a Send<'info>,
) -> (&'a UncheckedAccount<'info>, &'a UncheckedAccount<'info>) {
    (&accounts.event_authority, &accounts.program)
}

#[test]
fn event_discriminator_and_public_trait() {
    fn event_data<E: Event>(event: &E) -> Vec<u8> {
        event.data()
    }
    assert_eq!(Paid::DISCRIMINATOR, b"paid");
    assert_eq!(DefaultDiscriminator::DISCRIMINATOR.len(), 8);
    assert!(event_data(&Paid { amount: 4 }).starts_with(b"paid"));
}
