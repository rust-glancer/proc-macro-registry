use montycat_serialization_derive::{BinaryConvert, RuntimeSchema};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct Pointer(pub u64);
pub struct Timestamp(pub u64);

pub trait RuntimeSchema {
    fn pointer_and_timestamp_fields(&self) -> Vec<(&'static str, &'static str)>;
    fn field_names_and_types(&self) -> Vec<(&'static str, &'static str)>;
    fn schema_params() -> (HashMap<&'static str, &'static str>, &'static str);
}

#[derive(RuntimeSchema)]
#[montycat(crate = "crate")]
pub struct Row {
    pub ptr: Pointer,
    pub stamp: Timestamp,
}

#[derive(BinaryConvert, Default, Deserialize, Serialize)]
pub struct Record {
    pub value: u32,
}
