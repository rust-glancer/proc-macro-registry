#[saps::db_test]
async fn sample() {
    let _handle = TestDbHandle;
    let _pool: &saps::sqlx::Pool<saps::sqlx::Postgres> = pool;
}
