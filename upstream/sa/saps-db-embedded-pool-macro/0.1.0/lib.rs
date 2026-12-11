extern crate self as saps;

pub use postgresql_embedded;
pub use sqlx;
pub use tokio;

saps_db_embedded_pool_macro::define_embedded_pg_pool!(POOL, "DB_NAME", "DB_MAX");

pub fn existing_pool() -> Option<&'static sqlx::PgPool> {
    POOL.get()
}
