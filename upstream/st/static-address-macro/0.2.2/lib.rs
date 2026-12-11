use static_address::{account_address::AccountAddress, static_address};

pub const FIRST: AccountAddress = static_address!("0x1");
pub const ODD_DIGITS: AccountAddress = static_address!("0xAf1");
pub const EMPTY_DIGITS: AccountAddress = static_address!("0x");
pub const WITH_ESCAPE: AccountAddress = static_address!("0x\x31");

#[cfg(feature = "address20")]
pub const TWENTY_BYTES: AccountAddress =
    static_address!("0x0123456789abcdef0123456789abcdef01234567");

#[cfg(all(feature = "address32", not(feature = "address20")))]
pub const THIRTY_TWO_BYTES: AccountAddress =
    static_address!("0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef");
