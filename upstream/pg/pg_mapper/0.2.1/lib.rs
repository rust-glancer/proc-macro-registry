#[derive(pg_mapper::TryFromRow)]
pub struct Record {
    pub title: String,
    pub count: i64,
}

#[derive(pg_mapper::TryFromRow)]
pub struct Point(pub i32, pub i32);

pub fn decode(row: tokio_postgres::Row) -> Result<Record, tokio_postgres::Error> {
    Record::try_from(row)
}

#[derive(pg_mapper::TryFromRow)]
pub struct Count(pub i64);
