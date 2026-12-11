use macros_process_mining::{CustomRegistryEntity, big_types_list};
use process_mining::bindings::CustomRegistryValue;

#[derive(Debug, CustomRegistryEntity)]
pub struct CountHandle(u32);

impl CustomRegistryValue for CountHandle {
    fn kind_name() -> &'static str {
        "CountHandle"
    }

    fn to_value(&self) -> Result<serde_json::Value, String> {
        Ok(serde_json::json!(self.0))
    }
}

pub const BIG_TYPES: &[&str] = big_types_list!();
