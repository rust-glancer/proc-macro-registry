pub struct Row { pub value: i64 }

pub fn with_bind(value: i64) {
    let _query = sqlx::query_as!(Row, r#"SELECT CAST(? AS INTEGER) AS "value!: i64""#, value);
}
