#[salsa::query_group(QueriesStorage)]
pub trait Queries: salsa::Database {
    #[salsa::input]
    fn number(&self, key: u32) -> u32;

    fn doubled(&self, key: u32) -> u32;
}

fn doubled(db: &dyn Queries, key: u32) -> u32 {
    db.number(key) * 2
}

#[salsa::database(QueriesStorage)]
#[derive(Default)]
pub struct Db {
    storage: salsa::Storage<Self>,
}

impl salsa::Database for Db {}

pub fn update(db: &mut Db) -> u32 {
    db.set_number(1, 3);
    db.doubled(1)
}
