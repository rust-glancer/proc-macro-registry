#[cruxmont::pg_test::pg_test]
async fn sample() {
    let _handle = TestDbHandle;
    let _pool: &sqlx::Pool<sqlx::Postgres> = &*SQLX_POSTGRES_TEST_POOL;
}
