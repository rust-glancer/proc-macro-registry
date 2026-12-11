use derive_try_from_primitive::TryFromPrimitive;
use std::convert::TryFrom;

#[derive(TryFromPrimitive)]
#[repr(u16)]
pub enum Code {
    Started = 16,
    Completed,
}

pub fn code(value: u16) -> Result<Code, u16> {
    Code::try_from(value)
}
