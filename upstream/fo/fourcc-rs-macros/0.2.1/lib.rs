use fourcc::{fourcc, fourcc_rexport, FourCC};

pub const TEXT: FourCC = fourcc!("TEXT");
pub const NUMBER: FourCC = fourcc!(0x54_45_58_54);
pub const BYTES: FourCC = fourcc_rexport!(::fourcc b"CODE");
