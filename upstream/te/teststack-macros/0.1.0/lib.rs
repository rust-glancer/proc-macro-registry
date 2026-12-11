#![cfg(test)]

#[teststack::stack(postgres(db_name = "example"))]
#[tokio::test]
async fn queries(pool: sqlx::PgPool) {
    let _ = pool;
}
