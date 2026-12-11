#![allow(deprecated)]

use anchor_lang::{__private::AccountSize, prelude::*};

declare_id!("11111111111111111111111111111111");

#[state]
pub struct Counter {
    pub value: u64,
}

const FIXED_BYTES: u64 = 16;

#[state(FIXED_BYTES)]
pub struct FixedCounter {
    pub value: u64,
}

pub fn sizes(counter: &Counter, fixed: &FixedCounter) -> Result<(u64, u64)> {
    Ok((counter.size()?, fixed.size()?))
}
