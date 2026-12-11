#![allow(dead_code)]

use enum_primitive_derive::Primitive;
use num_traits::{FromPrimitive, ToPrimitive};

const OTHER: u16 = 7;

#[derive(Primitive)]
#[repr(u16)]
enum Code {
    Ok = 1u16,
    Other = OTHER as u16,
}

fn check() {
    let _: Option<Code> = Code::from_i64(1);
    let _: Option<u16> = Code::Other.to_u16();
    let _: Result<Code, &'static str> = Code::try_from(7u8);
    let _: Result<Code, &'static str> = Code::try_from(1i32);
}
