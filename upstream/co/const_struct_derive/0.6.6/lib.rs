use const_struct::{ConstStruct, U8};

#[derive(ConstStruct)]
pub struct Config {
    value: u8,
}

#[const_struct::const_compat(input, #[cfg(any())])]
const fn level(input: Config) -> u8 {
    input.value
}

#[allow(dead_code)]
type Byte = const_struct::parse_value!(u8, 7);

pub type Fallback = const_struct::match_end_with!(7, u8);

pub const RESULT: u8 = level(Config { value: 7 });
