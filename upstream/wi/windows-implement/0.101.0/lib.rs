#![allow(non_snake_case)]

use windows_core::{HRESULT, IUnknown, implement, interface};

#[interface("094d70d6-5202-44b8-abb8-43860da5aca2")]
pub unsafe trait IValue: IUnknown {
    pub fn GetValue(&self, value: *mut i32) -> HRESULT;
}

#[implement(IValue, Agile = false, TrustLevel = Partial)]
pub struct Value(pub i32);

impl IValue_Impl for Value_Impl {
    unsafe fn GetValue(&self, value: *mut i32) -> HRESULT {
        unsafe { *value = self.0 };
        HRESULT(0)
    }
}

pub fn value() -> IValue {
    Value(17).into()
}

#[implement]
pub struct Empty;

pub const STATIC: windows_core::StaticComObject<Empty> = Empty.into_static();
