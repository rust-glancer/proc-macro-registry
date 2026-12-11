use pgx::prelude::*;
use serde::{Deserialize, Serialize};

pgx::pg_module_magic!();

#[derive(
    Debug, PartialEq, Eq, PartialOrd, Ord, Hash, PostgresEnum, PostgresEq, PostgresOrd, PostgresHash,
)]
#[pgx(sql = false)]
pub enum Kind {
    Manual,
    Auto,
}

#[derive(Serialize, Deserialize, PostgresType)]
pub struct Wire {
    pub valid: bool,
}

#[derive(Clone, Copy, PostgresGucEnum)]
pub enum Mode {
    Visible,
    #[hidden]
    Internal,
}

#[pg_extern]
pub fn answer() -> i32 {
    42
}

#[pg_operator]
#[opname(===)]
fn equal(left: i32, right: i32) -> bool {
    left == right
}

#[pgx(sql = false)]
fn helper() {}

#[pg_guard]
extern "C" {
    fn external_value(value: i32) -> i32;
}

#[pg_trigger]
fn audit<'a>(
    trigger: &'a PgTrigger<'a>,
) -> Result<Option<PgHeapTuple<'a, pgx::AllocatedByPostgres>>, std::io::Error> {
    let _ = trigger;
    Ok(None)
}

extension_sql!("SELECT 1", name = "after_answer", requires = [answer]);
extension_sql_file!("../queries.sql", requires = [answer]);

#[pgx::pg_schema]
pub mod metrics {
    pub fn total() -> i64 {
        0
    }
}

pub fn metric_total() -> i64 {
    metrics::total()
}
