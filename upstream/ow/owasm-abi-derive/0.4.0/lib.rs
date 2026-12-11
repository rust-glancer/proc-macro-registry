extern crate oasis_std;
extern crate owasm_abi_derive;

use owasm_abi_derive::eth_abi;

#[eth_abi(Endpoint, Client)]
pub trait Contract {
    fn amount(&mut self) -> u64;
}

pub struct Meter;

impl Contract for Meter {
    fn amount(&mut self) -> u64 {
        1
    }
}

pub fn endpoint() -> Endpoint<Meter> {
    Endpoint::new(Meter)
}
