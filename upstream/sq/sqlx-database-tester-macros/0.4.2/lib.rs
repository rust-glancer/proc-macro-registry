#[sqlx_database_tester::test(pool(
    variable = "pool",
    transaction_variable = "tx",
    skip_migrations
))]
async fn connects() {
    let _ = pool.size();
    let _ = &mut tx;
}

#[sqlx_database_tester::test(
    pool(variable = "primary", skip_migrations),
    pool(
        variable = "replica",
        transaction_variable = "replica_tx",
        skip_migrations
    )
)]
async fn connects_to_two_pools() {
    let _ = (primary.size(), replica.size());
    let _ = &mut replica_tx;
}
