#[fn_abi::abi("C")]
pub fn increment(n: u32) -> u32 {
    n + 1
}

#[fn_abi::abi("C")]
pub unsafe extern "system" fn raw(_p: *mut u8) {}

#[fn_abi::abi("C")]
pub type Callback = unsafe fn(i32) -> i32;

#[fn_abi::abi("C")]
pub static CALLBACK: fn(u32) -> u32 = increment;

#[fn_abi::abi("C")]
pub const RAW: unsafe extern "system" fn(*mut u8) = raw;
