use starknet_rust::core::types::Felt;
use starknet_rust::macros::{felt_hex, short_string};

pub const HEX: Felt = felt_hex!("0x7f");
pub const NAME: Felt = short_string!("Cairo");
pub const EMPTY: Felt = short_string!("");
