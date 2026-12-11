use clickhouse::Row;
use serde::{Deserialize, Serialize};

#[derive(Row, Serialize, Deserialize)]
pub struct LogLine<'a> {
    #[serde(rename = "log.level")]
    pub level: &'a str,
    pub offset: u64,
    #[serde(skip)]
    pub internal_id: u32,
}

#[derive(Row)]
pub struct Pair(u16, u32);

pub fn columns() -> [&'static [&'static str]; 2] {
    [LogLine::COLUMN_NAMES, Pair::COLUMN_NAMES]
}

pub fn borrowed(log: LogLine<'_>) -> <LogLine<'static> as Row>::Value<'_> {
    log
}

#[derive(Row, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestLog {
    pub request_id: u32,
}

pub fn request_columns() -> &'static [&'static str] {
    RequestLog::COLUMN_NAMES
}
