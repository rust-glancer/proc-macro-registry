#![cfg(windows)]

use dll_syringe::payload_procedure;

#[payload_procedure]
pub fn increment(amount: u32) -> u32 {
    amount.saturating_add(1)
}
