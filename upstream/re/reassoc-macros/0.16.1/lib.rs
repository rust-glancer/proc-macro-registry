#[reassoc::algebraic_float]
pub trait Float: Copy {}

impl Float for f32 {}
impl Float for f64 {}

#[reassoc::passthrough]
pub struct Metres(f32);

impl std::ops::Add for Metres {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

#[reassoc::algebraic]
pub fn sum(a: f32, b: f32) -> f32 {
    a + b
}

#[reassoc::algebraic(skip)]
pub fn strict_sum(a: f32, b: f32) -> f32 {
    a + b
}

pub fn dot(a: f32, b: f32, c: f32) -> f32 {
    reassoc::alg!(a * b + c)
}

pub fn distance(a: Metres, b: Metres) -> Metres {
    reassoc::alg!(a + b)
}
