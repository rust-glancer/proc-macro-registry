use arkhe_kernel::{ArkheAction, ArkheComponent, ArkheEvent};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, ArkheAction)]
#[arkhe(type_code = 5001)]
pub struct Transfer;

#[derive(Serialize, Deserialize, ArkheComponent)]
#[arkhe(type_code = 5002, schema_version = 4)]
pub struct Balance {
    pub value: u32,
}

#[derive(Debug, Serialize, Deserialize, ArkheEvent)]
#[arkhe(type_code = 8001)]
pub struct Started;

pub fn version() -> u32 {
    <Balance as arkhe_kernel::state::traits::Component>::SCHEMA_VERSION
}
