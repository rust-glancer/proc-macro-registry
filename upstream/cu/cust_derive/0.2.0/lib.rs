#[cfg(feature = "cuda")]
#[derive(Clone, Copy, cust::DeviceCopy)]
pub struct Color(pub u32);

#[derive(Clone, Copy, cust_core::DeviceCopy)]
pub enum Format {
    Rgb,
    Rgba,
}

#[derive(Clone, Copy, cust_core::DeviceCopy)]
pub struct Pair<T, U>(pub T, pub U);

pub fn copy_pair(pair: Pair<u32, i16>) -> Pair<u32, i16> {
    fn requires_device_copy<T: cust_core::DeviceCopy>(value: T) -> T {
        value
    }
    requires_device_copy(pair)
}
