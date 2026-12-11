use diesel_migrations::{EmbeddedMigrations, embed_migrations as migrations};

pub const DEFAULT_DIRECTORY: EmbeddedMigrations = diesel_migrations::embed_migrations!();
pub const EXPLICIT_DIRECTORY: EmbeddedMigrations = migrations!("migrations");
