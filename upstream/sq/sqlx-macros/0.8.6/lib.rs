pub struct Row {
    pub value: i64,
}

pub fn with_bind(value: i64) {
    let _query = sqlx::query_as!(Row, r#"SELECT CAST(? AS INTEGER) AS "value!: i64""#, value);
}

pub mod codecs;
pub mod from_row;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

#[sqlx::test]
#[ignore]
async fn smoke() -> sqlx::Result<()> {
    Ok(())
}
