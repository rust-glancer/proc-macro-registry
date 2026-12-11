use auto_impl_ops::auto_ops;
use std::ops::{Add, AddAssign, Div};

#[derive(Clone, Default)]
pub struct Count(pub i32);

#[auto_ops]
impl Add for Count {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Count(self.0 + rhs.0)
    }
}

#[auto_ops(val_ref)]
impl Div for Count {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Count(self.0 / rhs.0)
    }
}

pub fn exercise() -> (Count, Count, Count) {
    let mut count = Count(8);
    let two = Count(2);
    count += &two;
    let mixed = &count + &two;
    let divided = mixed / &two;
    (count, two, divided)
}

#[derive(Clone)]
pub struct ScalarCount(pub i32);

#[auto_ops]
impl AddAssign<&i32> for ScalarCount {
    fn add_assign(&mut self, rhs: &i32) {
        self.0 += rhs;
    }
}

pub fn exercise_scalar() -> ScalarCount {
    let mut count = ScalarCount(1);
    count += 2;
    &count + &3
}
