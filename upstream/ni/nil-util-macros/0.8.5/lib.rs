#![feature(const_convert, const_ops, const_trait_impl)]

use nil_util::{BigInt, ClampNew, ConstDeref, F64Math};
use serde::Deserialize;

#[derive(BigInt)]
pub struct Counter(u128);

#[derive(Clone, Copy, ClampNew, ConstDeref, F64Math)]
pub struct Percent(f64);

impl Percent {
    pub const fn new(value: f64) -> Self {
        Self(value.clamp(0.0, 100.0))
    }
}

const impl From<Percent> for f64 {
    fn from(value: Percent) -> Self {
        value.0
    }
}
