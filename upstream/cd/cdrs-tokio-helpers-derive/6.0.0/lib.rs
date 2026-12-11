use cdrs_tokio::{DbMirror, IntoCdrsValue, TryFromRow, TryFromUdt};

#[derive(DbMirror, TryFromRow)]
pub struct Book {
    pub title: String,
}

#[derive(IntoCdrsValue, TryFromUdt)]
pub struct Payload {
    pub part: i32,
}

pub fn query() -> &'static str {
    Book::insert_query()
}

pub fn encode(payload: Payload) -> cdrs_tokio::types::value::Bytes {
    payload.into()
}
