#[derive(Clone, Copy, Debug, PartialEq, Eq, che_orm_macros::DbEnum)]
pub enum Status {
    #[db_enum(rename = "open")]
    Open,
    #[db_enum(rename = "closed")]
    Closed,
}

#[derive(che_orm_macros::Model)]
#[orm(table = "accounts")]
pub struct Account {
    #[orm(primary_key)]
    pub id: i64,
    pub name: String,
}
