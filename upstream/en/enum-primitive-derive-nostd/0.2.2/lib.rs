#![no_std]

use core::convert::TryFrom;
use enum_primitive_derive_nostd::Primitive;
use num_traits::ToPrimitive;

pub const OTHER: u16 = 10;

#[derive(Primitive)]
#[repr(u16)]
pub enum Code {
    Ok = 1,
    Other = OTHER as u16,
}

pub fn convert(value: u32, code: Code) -> (Result<Code, &'static str>, Option<u16>) {
    (Code::try_from(value), code.to_u16())
}
