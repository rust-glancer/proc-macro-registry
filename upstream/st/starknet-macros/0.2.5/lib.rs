use starknet::{
    core::types::Felt,
    macros::{felt, felt_dec, felt_hex, selector, short_string},
};

pub const SELECTOR: Felt = selector!("transfer");
pub const TEXT: Felt = short_string!("Token");
pub const NUMBER: Felt = felt!("17");
pub const DECIMAL: Felt = felt_dec!("24");
pub const HEX: Felt = felt_hex!("0x20");
