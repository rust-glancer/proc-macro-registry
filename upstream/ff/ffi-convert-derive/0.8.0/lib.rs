use ffi_convert::{AsRust, CDrop, CReprOf, RawPointerConverter};

pub struct Count {
    pub count: u32,
}

#[repr(C)]
#[derive(AsRust, CDrop, CReprOf, RawPointerConverter)]
#[target_type(Count)]
pub struct Native {
    #[target_name(count)]
    pub number: u32,
}

pub fn witness(value: Count) -> Result<Count, ffi_convert::AsRustError> {
    let native = Native::c_repr_of(value).expect("scalar conversion");
    let _: fn(Native) -> *const Native = Native::into_raw_pointer;
    native.as_rust()
}
