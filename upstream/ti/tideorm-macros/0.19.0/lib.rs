use tideorm::orm::{DeriveActiveEnum, DeriveValueType, EnumIter};
use tideorm::prelude::*;

#[tideorm::model(table = "people")]
pub struct Person {
    pub id: i64,
    pub label: String,
}

#[tideorm::scopes]
impl Person {
    pub fn visible(query: QueryBuilder<Self>, _limit: u32) -> QueryBuilder<Self> {
        query
    }
}

#[derive(FromQueryResult)]
pub struct Record {
    pub label: String,
}

#[derive(DeriveValueType)]
pub struct Count(pub i32);

#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum)]
#[orm(rs_type = "i32", db_type = "Integer")]
pub enum Mode {
    Idle = 1,
    Working = 2,
}

pub fn check(query: QueryBuilder<Person>) -> QueryBuilder<Person> {
    query.visible(8)
}
