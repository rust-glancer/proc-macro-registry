use tokio_pg_mapper::{FromTokioPostgresRow, PostgresMapper};

#[derive(PostgresMapper)]
#[pg_mapper(table = "user")]
pub struct User {
    pub id: i64,
}

pub fn convert(row: &tokio_postgres::row::Row) -> Result<User, tokio_pg_mapper::Error> {
    User::from_row_ref(row)
}
