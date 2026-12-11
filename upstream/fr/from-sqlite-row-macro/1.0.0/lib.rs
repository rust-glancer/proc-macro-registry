pub trait FromSqliteRow {
    fn from_row(row: &sqlite::Row) -> Self;
}

#[derive(from_sqlite_row_macro::FromSqliteRow)]
pub struct User {
    pub id: i64,
    pub name: String,
}
