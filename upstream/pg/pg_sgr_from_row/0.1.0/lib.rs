use pg_sgr_from_row::{FromJson, FromRow, FromRows};
use postgres::types::FromSql;

#[derive(FromRow, FromRows)]
pub struct Book {
    pub id: i32,
    pub author: Author,
    #[from_row(column = "book_title", default = "untitled".to_owned())]
    pub title: String,
    #[from_row(from = 0)]
    pub count: u32,
}

#[derive(serde::Deserialize, FromJson)]
pub struct Author {
    pub name: String,
}
