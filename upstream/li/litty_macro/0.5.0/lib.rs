#![allow(deprecated)]

use serde::{Deserialize, Serialize};

#[litty::literal("result")]
pub struct OldKind;

#[litty::serialize_literal(null)]
pub struct Marker;

#[litty::deserialize_literal("error")]
pub struct ErrorKind;

#[litty::serde_literal("v1")]
#[derive(Serialize, Deserialize)]
pub struct Version;

#[litty::serde_literals]
#[derive(Serialize, Deserialize)]
#[literals(kind = "record")]
pub struct Record {
    pub sequence: u64,
}

#[derive(litty::Literals)]
#[literals(kind = "old")]
pub struct OldRecord {
    pub id: u64,
}

#[derive(litty::SerializeLiterals)]
#[literals(kind("serializable", rename = "type"))]
pub struct Serializable {
    pub id: u32,
}

#[derive(litty::DeserializeLiterals)]
pub enum RecordKind {
    #[literal("ready")]
    Ready,
}
