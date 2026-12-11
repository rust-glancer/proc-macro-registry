use std::ops::{Add, Mul, Neg, Sub};

use fastcrypto_derive::{GroupOpsExtend, SilentDebug, SilentDisplay};

#[derive(SilentDebug, SilentDisplay)]
pub struct Key(pub Vec<u8>);

pub trait GroupElement {
    type ScalarType;
}

#[derive(Clone, Copy, GroupOpsExtend)]
pub struct Element(i32);

impl GroupElement for Element {
    type ScalarType = i32;
}

impl Add for Element {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Element {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Element {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<i32> for Element {
    type Output = Self;

    fn mul(self, value: i32) -> Self {
        Self(self.0 * value)
    }
}

pub fn exercise(value: &Element, other: &Element) -> Element {
    (value + other) * &2
}
