use toxi::db::Model;

#[derive(toxi_macros::Model, sqlx::FromRow)]
#[model(table = "records")]
pub struct Record {
    pub id: i64,
    pub title: String,
}

pub fn fields() -> &'static [&'static str] {
    Record::fields()
}
