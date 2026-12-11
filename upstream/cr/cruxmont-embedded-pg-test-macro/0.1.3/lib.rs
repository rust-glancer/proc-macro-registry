#[cruxmont::embedded_pg_test::embedded_pg_test]
async fn sample() {
    let _handle = TestDbHandle;
    let _pool: &sqlx::Pool<sqlx::Postgres> = &*SQLX_POSTGRES_TEST_POOL;
}
