#![allow(dead_code)]

use num_enum as runtime;
use num_enum::{FromPrimitive as Decode, IntoPrimitive, TryFromPrimitive, UnsafeFromPrimitive};

const LEGACY_CODE: i8 = 2;

#[derive(Decode, IntoPrimitive)]
#[repr(u16)]
enum Catch {
    A = 1,
    #[num_enum(catch_all)]
    Other(u16),
}

#[derive(Decode, num_enum::Default)]
#[repr(u8)]
enum Fallback {
    #[num_enum(default)]
    Unknown,
    Found,
}

#[derive(TryFromPrimitive, IntoPrimitive, UnsafeFromPrimitive)]
#[repr(i8)]
enum Checked {
    A = 1,
    #[num_enum(alternatives = [LEGACY_CODE])]
    B = 3,
}

struct MyError(u8);

impl MyError {
    fn new(value: u8) -> Self {
        Self(value)
    }
}

#[derive(TryFromPrimitive)]
#[repr(u8)]
#[num_enum(crate = crate::runtime, error_type(constructor = MyError::new, name = MyError))]
enum NamedError {
    A,
}

fn convert(number: u16) {
    let catch: Catch = number.into();
    let _: u16 = catch.into();
    let _: Fallback = Fallback::default();
    let _: Result<Checked, num_enum::TryFromPrimitiveError<Checked>> = 2_i8.try_into();
    let _: Result<NamedError, MyError> = 0_u8.try_into();
    let _: unsafe fn(i8) -> Checked = Checked::unchecked_transmute_from;
}
