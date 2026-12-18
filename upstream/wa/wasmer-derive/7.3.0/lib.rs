#[repr(C)]
#[derive(Clone, Copy, wasmer_derive::ValueType)]
pub struct Header {
    pub flag: u8,
    pub amount: u64,
}

pub fn accepts_value_type<T: wasmer_types::ValueType>() {}

pub fn check_header() {
    accepts_value_type::<Header>();
}
