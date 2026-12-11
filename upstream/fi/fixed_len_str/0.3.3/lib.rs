use core::num::NonZeroU8;
use fixed_len_str::{fixed_len_str, fixed_len_str_nz};

fixed_len_str!(12);
fixed_len_str_nz!(3);

pub fn plain(value: [u8; 12]) -> Result<FixedStr12, core::str::Utf8Error> {
    FixedStr12::new(value)
}

pub fn bytes(value: FixedStrNZ3) -> [NonZeroU8; 3] {
    value.into_bytes()
}
