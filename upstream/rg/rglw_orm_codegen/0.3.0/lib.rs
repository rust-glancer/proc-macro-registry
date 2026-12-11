use rglw_orm::{
    error::OrmError,
    pagination::{Page, Pagination},
    prelude::*,
    *,
};
use rglw_orm_codegen::trigger;

#[derive(Clone, Enum)]
pub enum State {
    Waiting,
    Finished,
}

#[derive(Clone, Default, sqlx::FromRow, Entity)]
#[table_name = "accounts"]
pub struct Account {
    #[primary_key]
    pub id: i64,
    pub name: String,
}

const AFTER_DELETE: &str = "AFTER DELETE";

impl Account {
    #[trigger(name = "cleanup", event = AFTER_DELETE)]
    pub fn cleanup() -> String {
        String::new()
    }
}
