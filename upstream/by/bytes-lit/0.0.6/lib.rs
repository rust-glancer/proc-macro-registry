use bytes_lit::{bytes, bytesmin};

pub const KEPT: [u8; 3] = bytes!(0x00_12_34);
pub const MINIMAL: [u8; 2] = bytesmin!(0b000000001_10101010);
pub const VERY_LONG: [u8; 17] = bytes!(0x100000000000000000000000000000000);
