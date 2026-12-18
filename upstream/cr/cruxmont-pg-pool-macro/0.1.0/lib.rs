cruxmont::pg_pool::define_pg_pool!(DB, "APP_DATABASE_URL", "APP_DATABASE_LIMIT");

pub const POOL: &std::sync::LazyLock<sqlx::postgres::PgPool> = &DB;
