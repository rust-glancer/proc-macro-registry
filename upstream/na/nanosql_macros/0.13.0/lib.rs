use nanosql_macros::{AsSqlTy, FromSql, InsertInput, Param, ResultRecord, Table, ToSql};

#[derive(AsSqlTy, FromSql, ToSql)]
pub struct UserId(pub i64);

#[derive(InsertInput, Param, ResultRecord, Table)]
#[nanosql(table = Record)]
pub struct Record {
    #[nanosql(primary_key, rename = "record_id")]
    pub id: UserId,
    #[nanosql(ignore)]
    pub cache: bool,
}
