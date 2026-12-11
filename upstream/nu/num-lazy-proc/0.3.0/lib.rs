use num_lazy_proc::generic_float;
use num_traits::Float;

#[generic_float(T)]
pub fn circumference<T: Float>(radius: T) -> T {
    2.0 * PI * radius
}

#[generic_float(T)]
pub fn pi<T: Float>() -> T {
    PI
}
