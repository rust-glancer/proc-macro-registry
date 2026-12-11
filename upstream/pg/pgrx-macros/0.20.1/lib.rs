use pgrx::{
    AggregateName as PgName, PostgresEnum as PgEnum, PostgresEq as PgEq,
    PostgresGucEnum as PgConfig, PostgresHash as PgHash, PostgresOrd as PgOrd,
    PostgresType as PgType, extension_sql as inline_sql, extension_sql_file as file_sql, opname,
    pg_cast as sql_cast, pg_extern as sql_fn, pg_guard as guarded, pg_guc_hook as guc_hook,
    pg_operator as sql_operator,
};
use serde::{Deserialize, Serialize};

#[derive(PgName)]
#[aggregate_name = "total"]
pub struct Total;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, PgEnum, PgEq, PgOrd, PgHash)]
pub enum Rank {
    Low,
    High,
}

#[derive(Serialize, Deserialize, PgType)]
pub struct Record {
    pub id: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PgConfig)]
pub enum Mode {
    #[name = c"fast"]
    Fast,
    #[hidden = true]
    Debug,
}

#[sql_fn]
pub fn earlier() -> i32 {
    1
}

#[pgrx::pgrx(sql = false)]
pub fn local_only(value: i32) -> i32 {
    value
}

#[sql_operator]
#[opname(+)]
pub fn add_numbers(left: i32, right: i32) -> i32 {
    left + right
}

inline_sql!("SELECT 1;", name = "inline_demo", requires = [earlier]);
file_sql!("warmup.sql", requires = [earlier]);

#[sql_cast(assignment)]
pub fn rank_is_high(rank: Rank) -> bool {
    rank == Rank::High
}

#[guarded]
pub extern "C-unwind" fn guarded_echo(value: i32) -> i32 {
    value
}

#[guc_hook(check)]
pub fn check_limit(value: i32) -> bool {
    value >= 0
}

#[test]
fn facade_aliases_expose_the_expected_rust_types() {
    use pgrx::aggregate::ToAggregateName;
    use pgrx::guc::GucEnum;

    assert_eq!(Total::NAME, "total");
    assert_eq!(Mode::from_ordinal(0), Mode::Fast);
    assert_eq!(Mode::Debug.to_ordinal(), 1);

    let _: extern "C-unwind" fn(i32) -> i32 = guarded_echo;
    let _: unsafe extern "C-unwind" fn(
        *mut i32,
        *mut *mut core::ffi::c_void,
        pgrx::pg_sys::GucSource::Type,
    ) -> bool = check_limit;
}
