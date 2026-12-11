use zephyr_sdk::prelude::{bincode, Condition, DatabaseInteract, ZephyrVal};
use zephyr_sdk::{DatabaseDerive, EnvClient};

#[derive(DatabaseDerive)]
#[with_name("balances")]
#[external("17")]
pub struct Balance {
    pub amount: u32,
    pub confirmed: bool,
}

pub fn balances(env: &EnvClient) -> Vec<Balance> {
    Balance::read_to_rows(env, None)
}
