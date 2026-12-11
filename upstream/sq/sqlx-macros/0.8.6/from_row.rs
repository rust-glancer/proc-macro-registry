use sqlx::{FromRow as SqlxFromRow, sqlite::SqliteRow};

#[derive(Default, sqlx::FromRow)]
#[sqlx(default, rename_all = "camelCase")]
pub struct NamedRow {
    pub account_id: i64,
    #[sqlx(rename = "handle", default)]
    pub username: String,
}

#[derive(Default)]
pub struct LocalValue;

#[derive(SqlxFromRow)]
pub struct Details {
    #[sqlx(flatten)]
    pub account: NamedRow,
    #[sqlx(skip)]
    pub local: LocalValue,
    #[sqlx(json)]
    pub settings: Vec<String>,
    #[sqlx(json(nullable))]
    pub labels: Option<Vec<String>>,
}

#[derive(SqlxFromRow)]
pub struct Borrowed<'row>(#[sqlx(skip)] pub &'row str);

#[derive(SqlxFromRow)]
pub struct Tuple<T>(pub T)
where
    T: Clone;

pub type SourceId = i64;

#[derive(SqlxFromRow)]
pub struct Converted {
    #[sqlx(try_from = "crate::from_row::SourceId")]
    pub id: u64,
}

pub fn from_named_row(row: &SqliteRow) -> sqlx::Result<Details> {
    Details::from_row(row)
}

pub fn from_tuple_row(row: &SqliteRow) -> sqlx::Result<Tuple<i64>> {
    Tuple::from_row(row)
}

pub fn from_borrowed_row(row: &SqliteRow) -> sqlx::Result<Borrowed<'_>> {
    Borrowed::from_row(row)
}

pub fn from_converted_row(row: &SqliteRow) -> sqlx::Result<Converted> {
    Converted::from_row(row)
}
