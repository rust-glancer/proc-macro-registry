use aprender_contracts_macros::{
    contract, contract_env_key, ensures, invariant, must_contract, requires,
};

#[contract("scale-v1", equation = "div")]
#[requires(value > 0.0)]
#[ensures(ret < value)]
pub fn scale(value: f64) -> f64 {
    value / 2.0
}

pub struct Values(Vec<u32>);

impl Values {
    #[invariant(!self.0.is_empty())]
    pub fn count(&self) -> usize {
        self.0.len()
    }
}

#[must_contract]
pub fn unbound() {}

pub const SCALE_BINDING: &str = contract_env_key!("scale-v1", "div");
