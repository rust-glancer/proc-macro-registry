use approx::{AbsDiffEq, RelativeEq};

#[derive(PartialEq, AbsDiffEq)]
pub struct Point {
    #[approx(skip)]
    pub label: String,
    pub x: f32,
    pub y: f32,
}

pub fn equal_point(left: &Point, right: &Point, epsilon: f32) -> bool {
    left.abs_diff_eq(right, epsilon)
}

type Scalar = f32;
const LIMIT: Scalar = 0.1;

#[derive(PartialEq, AbsDiffEq)]
#[approx(epsilon_type = Scalar)]
#[approx(default_epsilon = LIMIT)]
pub struct Sample(pub f32);

pub fn sample_epsilon() -> Scalar {
    Sample::default_epsilon()
}

#[derive(PartialEq, RelativeEq)]
pub struct Pair<T>(pub T, pub T);

pub fn equal_pair(left: &Pair<f32>, right: &Pair<f32>, tolerance: f32) -> bool {
    left.relative_eq(right, tolerance, tolerance)
}

#[derive(PartialEq, RelativeEq)]
pub enum Mode {
    #[approx(skip)]
    First(String),
    Second(f64),
}

pub fn equal_mode(left: &Mode, right: &Mode, tolerance: f64) -> bool {
    left.relative_eq(right, tolerance, tolerance)
}
