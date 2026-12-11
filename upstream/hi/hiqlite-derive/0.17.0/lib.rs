#[derive(hiqlite::FromRow)]
pub struct Record {
    pub revision: i64,
}

#[derive(hiqlite::TryFromRow)]
pub struct TryRecord {
    pub revision: i64,
}

#[derive(hiqlite::SqlShape)]
pub struct Shape {
    pub revision: i64,
}

#[derive(hiqlite::CacheVariants)]
pub enum Cache {
    Records,
}

pub const ONE: &str = hiqlite::sql!("SELECT revision FROM records");
pub const BATCH: &str = hiqlite::sql_batch!("SELECT 1; SELECT 2;");
pub const MAPPED: &str = hiqlite::sql_map!(Record, "SELECT revision FROM records");
