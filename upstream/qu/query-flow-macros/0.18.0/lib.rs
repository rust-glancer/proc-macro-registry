use query_flow::{Db, QueryError};
use query_flow_macros::{asset_key, query};

#[asset_key(asset = String)]
pub struct ConfigKey(pub u64);

#[query(name = "Double")]
pub fn double(_db: &impl Db, value: u64) -> Result<u64, QueryError> {
    Ok(value * 2)
}
