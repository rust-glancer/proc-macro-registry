use cffi_impl::marshal;

#[marshal]
pub fn combine(a: u32, b: u32) -> u32 {
    a + b
}

#[marshal(callback)]
pub fn scale(a: u32, b: u32) -> u32 {
    a * b
}

#[marshal]
pub fn flip(value: bool) -> bool {
    !value
}

pub fn witness() -> (
    extern "C" fn(u32, u32) -> u32,
    extern "C" fn(u32, u32, cffi::RetCallback<u32>),
) {
    (combine, scale)
}

#[marshal]
pub fn notify(_value: u32) {}

pub const NOTIFY: extern "C" fn(u32) = notify;
