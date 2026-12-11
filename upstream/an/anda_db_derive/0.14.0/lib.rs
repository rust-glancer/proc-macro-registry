#[derive(anda_db_schema::AndaDBSchema)]
pub struct Record {
    pub _id: u64,
    #[unique]
    #[serde(rename = "title")]
    pub name: String,
    #[serde(skip)]
    pub local: bool,
}

#[derive(anda_db_schema::FieldTyped)]
pub struct Nested {
    #[serde(rename = "enabled")]
    pub active: bool,
    pub count: i64,
}
