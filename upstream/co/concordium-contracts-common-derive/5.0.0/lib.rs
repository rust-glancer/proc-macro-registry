use concordium_contracts_common_derive::{Deserial, SchemaType, Serial, Serialize};

#[derive(Serial, Deserial, SchemaType)]
pub struct Pair {
    pub first: u32,
    pub second: u64,
}

#[derive(Serialize)]
pub struct Message {
    pub code: u32,
}
