use core::ops::Neg;

use num_derive::{
    Float, FromPrimitive, Num, NumCast, NumOps, One, Signed, ToPrimitive, Unsigned, Zero,
};
use num_traits as math;

#[derive(FromPrimitive, ToPrimitive)]
pub enum Color {
    Red = 2,
    Green,
}

#[derive(
    Clone,
    Copy,
    PartialEq,
    PartialOrd,
    Num,
    NumCast,
    NumOps,
    FromPrimitive,
    ToPrimitive,
    Float,
    Signed,
    Zero,
    One,
)]
pub struct Measure(pub f32);

impl Neg for Measure {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

#[derive(Clone, Copy, PartialEq, Num, NumOps, Unsigned, Zero, One)]
pub struct Natural(pub u32);

#[derive(Clone, Copy, PartialEq, FromPrimitive, ToPrimitive, NumOps, Num, NumCast, Zero, One)]
#[num_traits = "math"]
pub struct Alias(pub i32);

pub fn from_color(value: i64) -> Option<Color> {
    <Color as math::FromPrimitive>::from_i64(value)
}

pub fn float_methods(value: Measure) -> (Measure, Measure) {
    use math::Float as _;
    value.sin_cos()
}

pub fn cast_measure(value: i32) -> Option<Measure> {
    math::cast(value)
}

pub fn natural(value: &str) -> Result<Natural, <u32 as math::Num>::FromStrRadixErr> {
    use math::Num as _;
    Natural::from_str_radix(value, 10)
}

pub fn signed<T: math::Signed>(value: T) -> T {
    value.abs()
}

pub fn unsigned<T: math::Unsigned>(value: T) -> T {
    value
}

pub fn from_alias(value: i32) -> Option<Alias> {
    <Alias as math::FromPrimitive>::from_i32(value)
}

#[derive(FromPrimitive)]
#[num_traits = "numbers"]
pub enum Direction {
    Up,
    Down,
}

use num_traits as numbers;

pub fn aliases() {
    use numbers::{FromPrimitive as _, Num as _};

    let from_number = Direction::from_i64(1);
    let _: Option<Direction> = from_number;
    let _: Option<Alias> = math::cast(7_u8);
    let _: Result<Alias, _> = Alias::from_str_radix("12", 10);
}
