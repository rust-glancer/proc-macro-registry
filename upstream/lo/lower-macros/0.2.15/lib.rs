#![cfg_attr(feature = "float_intrinsics", feature(core_intrinsics))]

pub struct Amount(u32);

impl Amount {
    pub fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

pub fn ordinary(left: Amount, right: Amount) -> Amount {
    lower::math!(left + right)
}

pub fn wrapping(left: u32) -> u32 {
    lower::wrapping::math!(left + 1)
}

pub fn saturating(mut left: u32, right: u32) -> u32 {
    lower::saturating::math!(left -= right);
    left
}

#[lower::apply(wrapping)]
pub fn function(left: u32, right: u32) -> u32 {
    left + right
}

#[cfg(feature = "float_intrinsics")]
pub fn floats(left: f32, right: f32) -> (f32, f32) {
    // The intrinsic requires finite inputs and a finite computation result.
    let left = left.clamp(-1.0, 1.0);
    let right = right.clamp(-1.0, 1.0);
    if left.is_nan() || right.is_nan() {
        return (0.0, 0.0);
    }
    (
        unsafe { lower::fast::math!(left + right) },
        lower::algebraic::math!(left * right),
    )
}
