use sea_orm_rocket as rocket_db_pools;
use sea_orm_rocket::{Database, MockPool};

#[derive(Database)]
#[database("sea_orm")]
pub struct Db(MockPool);

pub fn pool(database: &Db) -> &MockPool {
    database
}
