use rust_decimal::Decimal;
use rust_decimal_macros::dec;

pub const SCIENTIFIC: Decimal = dec!(-1.25e-2);
pub const OCTAL_EXPONENT: Decimal = dec!(-1_777, exp -3, radix 8);
pub const BASE_36: Decimal = dec!(z1, radix 36);
