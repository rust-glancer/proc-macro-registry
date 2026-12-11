#[derive(Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow, viewset::Entity)]
#[entity(table = "records")]
pub struct Record {
    pub id: i64,
    pub title: String,
}

pub fn table() -> &'static str {
    <Record as viewset::Entity>::TABLE
}
