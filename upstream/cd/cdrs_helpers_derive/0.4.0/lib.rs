use cdrs::frame::traits::{IntoBytes, TryFromRow, TryFromUDT};
use cdrs::types::from_cdrs::FromCDRSByName;
use cdrs::types::rows::Row;
use cdrs::types::udt::UDT;
use cdrs::types::value::Bytes;
use cdrs_helpers_derive::{DBMirror, IntoCDRSValue, TryFromRow, TryFromUDT};

#[derive(DBMirror, IntoCDRSValue, TryFromRow, TryFromUDT)]
pub struct Book {
    pub id: i32,
    pub title: Option<String>,
}

pub fn values(book: Book) -> (Bytes, &'static str) {
    (book.into(), Book::insert_query())
}

pub fn decode(row: Row, udt: UDT) -> cdrs::Result<(Book, Book)> {
    Ok((Book::try_from_row(row)?, Book::try_from_udt(udt)?))
}
