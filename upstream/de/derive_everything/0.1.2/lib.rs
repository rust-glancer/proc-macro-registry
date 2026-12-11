use derive_everything::{
    derive_enum_everything, derive_everything, derive_float_enum_everything,
    derive_float_everything,
};

#[derive_everything]
#[repr(transparent)]
pub struct Count<T>(T);

#[derive_enum_everything]
pub enum Choice {
    Count(u64),
    Empty,
}

#[derive_float_everything]
pub struct Point {
    value: f64,
}

#[derive_float_enum_everything]
pub enum Quantity {
    Positive(f64),
    Empty,
}

pub fn sample(choice: &Choice, a: &Quantity, b: &Quantity) -> (Point, Choice, bool) {
    (Point::default(), choice.clone(), a <= b)
}
