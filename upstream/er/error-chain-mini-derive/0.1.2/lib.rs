extern crate error_chain_mini;

#[macro_use]
extern crate error_chain_mini_derive;

use error_chain_mini::ErrorKind as _;

#[derive(ErrorKind)]
pub enum Fault {
    Missing,
    #[msg(short = "bad index", detailed = "index {}", 0)]
    Index(u32),
}

#[derive(ErrorKind)]
#[msg(short = "missing record")]
pub struct Missing;

pub fn details(fault: &Fault, missing: &Missing) -> (String, String) {
    (fault.detailed(), missing.to_string())
}
