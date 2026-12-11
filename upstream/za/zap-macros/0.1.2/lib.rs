use zap_macros::zap_module;

extern crate self as zap_sdk;
extern crate self as zapsdk;

pub type ZapValue = i32;
pub const ABI_VERSION: u32 = 1;

pub trait IntoZapValue {}

#[repr(C)]
pub struct ZapFunction {
    pub name: *const i8,
    pub arity: u32,
    pub function: *const std::ffi::c_void,
}

// The generated static only contains pointers to static strings and functions.
unsafe impl Sync for ZapFunction {}

#[repr(C)]
pub struct ZapConstant {
    pub name: *const i8,
    pub value: ZapValue,
}

#[repr(C)]
pub struct ZapModule {
    pub abi_version: u32,
    pub function_count: u32,
    pub functions: *const ZapFunction,
    pub constant_count: u32,
    pub constants: *const ZapConstant,
}

pub mod wrapper {
    pub unsafe fn invoke0(_: *const i32, _: u32, callback: fn()) -> i32 {
        callback();
        0
    }

    pub unsafe fn invoke2(_: *const i32, _: u32, _: fn(i32, i32) -> i32) -> i32 {
        unimplemented!()
    }
}

#[zap_module]
mod analytics {
    #[zap_export(name = "sum")]
    fn add(left: i32, right: i32) -> i32 {
        left + right
    }

    #[zap_export]
    fn clear() {}
}

pub fn initializer() -> extern "C" fn() -> *mut ZapModule {
    analytics::module_init
}
