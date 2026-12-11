use anchor_lang::prelude::*;
use hpl_toolkit_macro_platform_gate::platform_gate;

pub fn id() -> Pubkey {
    Pubkey::default()
}

platform_gate!();
