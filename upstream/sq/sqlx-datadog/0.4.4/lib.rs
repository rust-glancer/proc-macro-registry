#[sqlx_datadog::instrument_query(skip(pool), db = pool, query = sql)]
pub async fn query_label(pool: &sqlx::MySqlPool) -> &'static str {
    let sql = "SELECT 1";
    sql
}
