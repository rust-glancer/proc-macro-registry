#![allow(non_snake_case)]

use windows::core::{HRESULT, IUnknown, implement, interface};

#[interface("094d70d6-5202-44b8-abb8-43860da5aca2")]
pub unsafe trait IValue: IUnknown {
    pub fn GetValue(&self, value: *mut i32) -> HRESULT;
}

#[implement(IValue)]
pub struct Value(pub i32);

impl IValue_Impl for Value {
    unsafe fn GetValue(&self, value: *mut i32) -> HRESULT {
        unsafe { *value = self.0 };
        HRESULT(0)
    }
}

pub fn read(source: Value) -> HRESULT {
    let interface: IValue = source.into();
    let mut value = 0;
    unsafe { interface.GetValue(&mut value) }
}
