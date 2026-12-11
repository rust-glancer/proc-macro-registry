use fixed_macro::__fixed::types::{I4F12, U4F12, U8F8};
use fixed_macro::fixed;

pub const ZERO: U8F8 = fixed!(0: U8F8);
pub const FRACTION: U4F12 = fixed!(0.125: U4F12);
pub const SIGNED: I4F12 = fixed!(-0.125: I4F12);
