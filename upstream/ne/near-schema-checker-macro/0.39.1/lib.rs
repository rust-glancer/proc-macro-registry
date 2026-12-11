use near_schema_checker_lib::{ProtocolSchema, ProtocolSchemaInfo};

pub struct Identifier(u32);

#[derive(ProtocolSchema)]
pub struct Header {
    pub sequence: u64,
    pub id: Identifier,
}

#[derive(ProtocolSchema)]
pub enum Mode {
    Plain = 4,
    Fast,
    Slow = 15,
}

pub fn registered() -> [ProtocolSchemaInfo; 2] {
    Header::ensure_registration();
    Mode::ensure_registration();
    [Header_INFO, Mode_INFO]
}
