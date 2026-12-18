use turso_sdk_kit_macros::signature;

mod bindings {
    extern "C" {
        pub fn count(raw: *mut std::ffi::c_void, limit: u32) -> i32;
        pub fn reset();
        pub fn increment(value: u32) -> u32;
    }
}

#[signature(crate::bindings)]
pub unsafe extern "C" fn count(_raw: *mut std::ffi::c_void, limit: u32) -> i32 {
    limit as i32
}

#[signature(crate::bindings)]
pub extern "C" fn reset() {}

#[signature(crate::bindings)]
pub extern "C" fn increment(mut value: u32) -> u32 {
    value += 1;
    value
}
