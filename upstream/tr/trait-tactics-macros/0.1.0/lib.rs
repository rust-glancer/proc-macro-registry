use std::ops::{Add, AddAssign};
use trait_tactics_macros::{binop_via_assign, partial_ord_via_ord};

#[derive(Ord, PartialEq, Eq)]
pub struct Count(pub u32);

#[partial_ord_via_ord]
impl PartialOrd for Count {}

impl AddAssign for Count {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

#[binop_via_assign(fn = add, assign = AddAssign::add_assign)]
impl Add for Count {}
