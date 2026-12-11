#![allow(unexpected_cfgs)]

use crucible_fuzz_macro::crucible_fuzz;

pub struct Counter {
    pub total: u32,
}

#[crucible_fuzz]
pub fn count(fixture: &mut Counter, #[range(0..=10)] n: u8) {
    fixture.total += u32::from(n);
}
