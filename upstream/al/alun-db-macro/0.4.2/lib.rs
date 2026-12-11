#[derive(alun_db_macro::Row)]
pub struct Record {
    pub title: String,
    pub total: i64,
}

#[derive(alun_db_macro::Model)]
#[table("records")]
pub struct StoredRecord {
    #[key]
    pub id: i64,
    pub title: String,
}

#[derive(alun_db_macro::TypeMapper)]
pub enum TextState {
    Waiting,
    Active,
}

#[derive(alun_db_macro::TypeMapper)]
#[int]
pub enum IntegerState {
    Waiting = 4,
    Active,
}

pub fn stored_state() -> alun_db_core::stmt::Value {
    TextState::Waiting.into()
}
