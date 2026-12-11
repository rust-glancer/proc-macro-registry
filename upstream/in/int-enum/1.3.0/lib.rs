#![allow(dead_code)]

use int_enum::IntEnum;

#[derive(IntEnum)]
#[repr(i16, align(4))]
enum Code {
    Minus = -1,
    Zero,
    Two = 1 << 1,
}

#[derive(IntEnum)]
enum DefaultCode {
    Error,
    Success,
}

fn check() {
    let _: i16 = Code::Minus.into();
    let _: Result<Code, i16> = Code::try_from(-1);
    let _: Result<DefaultCode, isize> = DefaultCode::try_from(0);
}
