use acme_macros::autodiff;

pub fn slope(x: f64, y: f64) -> f64 {
    autodiff!(x: x * y)
}

pub fn constant_slope() -> f64 {
    autodiff!(time: 9.1)
}
