//! Suffixed literals retain their integer type and sign in constant expressions.

use std::num::{NonZeroI32, NonZeroU16};

pub const HEX: NonZeroU16 = nonzero::nonzero!(0x1234u16);
pub const NEGATIVE: NonZeroI32 = nonzero::nonzero!(-17i32);

#[test]
fn the_integer_values_remain_unchanged() {
    assert_eq!(HEX.get(), 0x1234);
    assert_eq!(NEGATIVE.get(), -17);
}
