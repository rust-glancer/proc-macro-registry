use serde_unit_struct::{Deserialize_unit_struct, Serialize_unit_struct};

#[derive(Deserialize_unit_struct, Serialize_unit_struct)]
#[serde_unit_struct(alias = "OldValidator", alias = "Legacy")]
pub struct Validator;

pub fn canonicalize(input: &str) -> serde_json::Result<String> {
    let current: Validator = serde_json::from_str(input)?;
    serde_json::to_string(&current)
}
