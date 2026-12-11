use db_rs::{Db, Logger, Single};
use db_rs_derive::Schema;

#[derive(Schema)]
pub struct Store {
    pub value: Single<u32>,
}

pub fn logger(store: &Store) -> &Logger {
    store.get_logger()
}
