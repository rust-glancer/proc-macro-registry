use hpl_toolkit::schema::{Schema, SchemaValue, ToSchema};
use hpl_toolkit::utils::VecMap;

#[derive(ToSchema)]
pub struct Record {
    name: String,
    count: u32,
}

#[derive(ToSchema)]
pub struct Key(u64);

#[derive(ToSchema)]
pub enum Flag {
    Active,
    Disabled,
}

pub fn check(record: &Record, flag: &Flag) -> (Schema, SchemaValue, SchemaValue) {
    (Key::schema(), record.schema_value(), flag.schema_value())
}
