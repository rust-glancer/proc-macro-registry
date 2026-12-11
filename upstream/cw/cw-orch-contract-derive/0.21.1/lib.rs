use cosmwasm_std::Empty;
use cw_orch::interface;

#[interface(Empty, Empty, Empty, Empty)]
pub struct Named;

#[interface(Empty, Empty, Empty, Empty, id = "witness")]
pub struct Fixed;

pub fn interfaces<Chain>(chain: Chain, another: Chain) -> (Named<Chain>, Fixed<Chain>) {
    (Named::new("witness", chain), Fixed::new(another))
}
