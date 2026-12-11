use rocket_sync_db_pools::{database, rusqlite};

#[database("entries")]
pub struct Entries(pub(crate) rusqlite::Connection);

pub async fn read_count(connection: &Entries) -> rusqlite::Result<u32> {
    connection
        .run(|db| db.query_row("select 1", [], |row| row.get(0)))
        .await
}
