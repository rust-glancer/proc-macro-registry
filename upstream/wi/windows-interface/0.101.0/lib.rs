#![allow(non_snake_case)]

use windows_core::{HRESULT, IUnknown, implement, interface};

#[interface("094d70d6-5202-44b8-abb8-43860da5aca2")]
pub unsafe trait IValue: IUnknown {
    pub fn GetValue(&self, value: *mut i32) -> HRESULT;
}

#[interface("284f39ef-46f2-4e4d-a2bd-c25fb740fba1")]
pub unsafe trait IChild: IValue {
    pub fn Ping(&self) -> HRESULT;
}

#[implement(IChild)]
pub struct Value(pub i32);

impl IValue_Impl for Value_Impl {
    unsafe fn GetValue(&self, value: *mut i32) -> HRESULT {
        unsafe { *value = self.0 };
        HRESULT(0)
    }
}

impl IChild_Impl for Value_Impl {
    unsafe fn Ping(&self) -> HRESULT {
        HRESULT(0)
    }
}

pub fn read(value: &IChild) -> HRESULT {
    let mut result = 0;
    unsafe { value.GetValue(&mut result) }
}
