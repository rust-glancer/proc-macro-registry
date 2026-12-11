use nova_ta_core::{Complex, Num, Real, complex_impl, math_impl, real_impl};

pub fn sum<T: Num>(a: T, b: T) -> Result<T, T::Error> {
    Ok(math_impl!(core::convert::identity, T, a + b))
}

pub fn exp<T: Real>(x: T) -> Result<T, T::Error> {
    Ok(real_impl!(core::convert::identity, T, exp(x)))
}

pub fn sum_complex<T: Complex>(a: T, b: T) -> Result<T, T::Error> {
    Ok(complex_impl!(core::convert::identity, T, a + b))
}
