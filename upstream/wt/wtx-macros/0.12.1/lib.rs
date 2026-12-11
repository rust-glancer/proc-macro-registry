use wtx_macros::{FromVars, Lease, Table, main};

#[derive(Lease, Table)]
pub struct Config {
    pub key: String,
    pub port: u16,
}

#[derive(FromVars)]
pub struct Environment {
    pub port: u16,
}

pub const FIELDS: &str = Config::table_fields();

#[main]
async fn main() {}

#[wtx_macros::test]
async fn wraps_async_body() {
    assert_eq!(2 + 2, 4);
}
