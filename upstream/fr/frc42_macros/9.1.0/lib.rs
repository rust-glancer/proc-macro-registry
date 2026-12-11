use frc42_dispatch::method_hash;

pub const CONSTRUCTOR: u64 = method_hash!("Constructor");
pub const TRANSFER: u64 = method_hash!("Transfer");
pub const CUSTOM: u64 = method_hash!("CustomMethod");

pub fn name(method: u64) -> Option<&'static str> {
    match method {
        method_hash!("Constructor") => Some("Constructor"),
        method_hash!("Transfer") => Some("Transfer"),
        _ => None,
    }
}
