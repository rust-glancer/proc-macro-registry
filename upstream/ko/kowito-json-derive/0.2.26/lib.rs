use kowito_json_derive::KJson;
use serde::Serialize as _;

#[derive(KJson)]
pub struct Empty;

#[derive(KJson)]
pub struct Amount(pub u64);

#[derive(KJson)]
pub struct Text(pub String);
