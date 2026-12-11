use near_units::{parse_gas, parse_near};

pub const DEPOSIT: u128 = parse_near!("1 N");
pub const GAS_UNIT: u128 = parse_gas!("1 TGas");
pub const GAS_LIMIT: u128 = parse_gas!("2 TGas");
