use bobcat_cd::{EvmCdDeserialise, EvmCdSerialise};

#[derive(EvmCdSerialise, EvmCdDeserialise)]
pub struct Token {
    pub amount: u32,
}

#[derive(EvmCdSerialise, EvmCdDeserialise)]
pub enum Choice {
    First,
    Second,
}
