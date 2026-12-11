extern crate self as saps;

pub extern crate sqlx;

saps_db_pool_macro::define_pg_pool!(POOL, "DATABASE_URL", "DB_MAX_CONNECTIONS");

fn options() -> sqlx::postgres::PgConnectOptions {
    sqlx::postgres::PgConnectOptions::new()
}

saps_db_pool_macro::define_pg_pool!(PROFILE_POOL, connect_options = options, "MAX_CONNECTIONS");
