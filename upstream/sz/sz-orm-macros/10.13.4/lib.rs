#[derive(sz_orm_macros::Builder, sz_orm_macros::FromQueryResult)]
pub struct Account {
    pub id: i64,
    #[builder(default = "pending".to_owned())]
    #[column(name = "account_name")]
    pub name: String,
}

#[derive(sz_orm_macros::FromRow)]
pub struct Row {
    pub id: i64,
}

#[derive(sz_orm_macros::Governed)]
pub struct GovernedAccount {
    #[pii]
    #[mask(strategy = "hash")]
    pub token: String,
}

#[sz_orm_macros::api_stable]
pub struct Stable;

#[sz_orm_macros::api_beta]
pub struct Beta;
