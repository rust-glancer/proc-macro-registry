use serde::{Deserialize, Serialize};

#[derive(clickhouse::Row, Deserialize, Serialize)]
pub struct Record {
    pub request_id: u64,
    #[serde(rename = "user.id")]
    pub user: u32,
    #[serde(skip_deserializing)]
    pub hidden: String,
}

#[derive(clickhouse::Row)]
pub struct Pair(u32, u64);

pub const NAMED_COLUMNS: &[&str] = <Record as clickhouse::Row>::COLUMN_NAMES;
pub const TUPLE_COLUMNS: &[&str] = <Pair as clickhouse::Row>::COLUMN_NAMES;
