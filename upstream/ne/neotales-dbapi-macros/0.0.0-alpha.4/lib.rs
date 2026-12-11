use neotales_dbapi as facade;
use neotales_dbapi::{FromRow, Table, ToRow, query::SqlQuery, sql};

#[derive(Table)]
#[db(table = "users", schema = "public")]
pub struct User {
    #[db(primary_key, rename = "user_id")]
    pub id: u32,
    #[db(skip)]
    pub cache: String,
}

#[derive(FromRow)]
#[db(crate = "neotales_dbapi")]
pub struct Record {
    #[db(rename = "score", try_from = "i64", default)]
    pub score: u32,
}

#[derive(ToRow)]
pub struct Update {
    #[db(rename = "payload", skip_if_none)]
    pub value: Option<i64>,
    #[db(skip)]
    pub local: String,
}

pub fn select(value: i64) -> SqlQuery {
    sql!(crate = facade, "SELECT * FROM items WHERE id = {value}")
}

#[derive(FromRow)]
pub struct Count(pub u32);

pub fn count_from_row(row: &neotales_dbapi::Row) -> Result<Count, neotales_dbapi::DbError> {
    Count::from_row(row)
}
