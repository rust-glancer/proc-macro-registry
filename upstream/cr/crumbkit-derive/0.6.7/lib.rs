use crumbkit::{Code, Failure, Row};
use schemars::JsonSchema;
use serde::Serialize;
use std::fmt;

const MISSING: Code<'static> = Code::from_spelling("example::records::missing");

#[derive(Debug, Failure)]
pub enum Error {
    #[failure(code = MISSING, hint = "Add the file")]
    Missing,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("missing")
    }
}

impl std::error::Error for Error {}

#[derive(JsonSchema, Row, Serialize)]
#[row(whole)]
pub struct Record {
    #[row(column, uncut)]
    pub id: u32,
    #[row(column)]
    #[serde(rename = "label")]
    pub name: String,
}
